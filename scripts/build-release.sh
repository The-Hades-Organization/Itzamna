#!/usr/bin/env bash
#
# Builds a single-file Linux x86_64 release of a commit, inside a container.
#
#   scripts/build-release.sh [--ref <commit>] [--version <v>] [--jobs <n>]
#                            [--out <dir>] [--min-free-gb <n>] [--keep-cache]
#
# Output: <out>/itzamna-<version>-x86_64 and <out>/SHA256SUMS (default out: target/dist/).
#
# Only committed files are built. The build uses its own BuildKit builder, so
# removing it at the end frees all the disk it took and leaves the cache and the
# images of other projects alone. --keep-cache keeps the builder for the next run.

set -euo pipefail

readonly BUILDER=itzamna-release
readonly BUILDKIT_IMAGE=moby/buildkit:buildx-stable-1
readonly MAX_GLIBC=2.39
readonly MAX_BYTES=134217728 # default upload limit of Hephaestus (128 MiB)

die() {
  printf 'build-release: %s\n' "$*" >&2
  exit 1
}

usage() {
  sed -n '3,13p' "$0" | sed 's/^# \{0,1\}//'
}

value_of() {
  [[ $# -ge 2 && -n $2 ]] || die "$1 needs a value"
  printf '%s' "$2"
}

ref=HEAD
version=
jobs=0
out=
min_free_gb=8
keep_cache=false

while [[ $# -gt 0 ]]; do
  case $1 in
    --ref) ref=$(value_of "$@"); shift 2 ;;
    --version) version=$(value_of "$@"); shift 2 ;;
    --jobs) jobs=$(value_of "$@"); shift 2 ;;
    --out) out=$(value_of "$@"); shift 2 ;;
    --min-free-gb) min_free_gb=$(value_of "$@"); shift 2 ;;
    --keep-cache) keep_cache=true; shift ;;
    -h | --help) usage; exit 0 ;;
    *) die "unknown option: $1 (see --help)" ;;
  esac
done

[[ $jobs =~ ^[0-9]+$ ]] || die "--jobs must be a number"
[[ $min_free_gb =~ ^[0-9]+$ ]] || die "--min-free-gb must be a number"

root=$(git -C "$(dirname "${BASH_SOURCE[0]}")" rev-parse --show-toplevel)
commit=$(git -C "$root" rev-parse --verify --quiet "$ref^{commit}") || die "unknown commit: $ref"
version=${version:-$(git -C "$root" rev-parse --short=12 "$commit")}
[[ $version =~ ^[A-Za-z0-9][A-Za-z0-9._-]{0,63}$ ]] || die "invalid version: $version"
out=${out:-$root/target/dist}

git -C "$root" show "$commit:Cargo.toml" | grep -q '^embed-site *=' \
  || die "commit $commit has no embed-site feature; the binary would depend on target/site"
git -C "$root" cat-file -e "$commit:scripts/release.Dockerfile" 2>/dev/null \
  || die "commit $commit has no scripts/release.Dockerfile"

docker buildx version >/dev/null 2>&1 || die "docker with buildx is required"
docker_root=$(docker info --format '{{.DockerRootDir}}') || die "the docker daemon is not reachable"
[[ -d $docker_root ]] || docker_root=/
free_gb=$(df --output=avail -BG "$docker_root" | tail -n 1 | tr -dc '0-9')
((free_gb >= min_free_gb)) \
  || die "$free_gb GB free on $docker_root, $min_free_gb GB needed (--min-free-gb overrides)"

work=$(mktemp -d)
had_buildkit=true
docker image inspect "$BUILDKIT_IMAGE" >/dev/null 2>&1 || had_buildkit=false

cleanup() {
  rm -rf "$work"
  if [[ $keep_cache == false ]]; then
    docker buildx rm --force "$BUILDER" >/dev/null 2>&1 || true
    if [[ $had_buildkit == false ]]; then
      docker image rm "$BUILDKIT_IMAGE" >/dev/null 2>&1 || true
    fi
  fi
}
trap cleanup EXIT
trap 'exit 130' INT
trap 'exit 143' TERM

if ! docker buildx inspect "$BUILDER" >/dev/null 2>&1; then
  docker buildx create --name "$BUILDER" --driver docker-container \
    --driver-opt "image=$BUILDKIT_IMAGE" >/dev/null
fi

printf 'Building %s as version %s\n' "$commit" "$version"
git -C "$root" archive --format=tar "$commit" \
  | docker buildx build --builder "$BUILDER" --platform linux/amd64 \
    --file scripts/release.Dockerfile --build-arg "BUILD_JOBS=$jobs" \
    --output "type=local,dest=$work/out" -

glibc=$(sed 's/^GLIBC_//' "$work/out/glibc-required")
[[ -n $glibc ]] || die "could not read the glibc version the binary needs"
newest=$(printf '%s\n%s\n' "$glibc" "$MAX_GLIBC" | sort -V | tail -n 1)
[[ $newest == "$MAX_GLIBC" ]] || die "the binary needs glibc $glibc, newer than $MAX_GLIBC"
bytes=$(stat -c %s "$work/out/itzamna")
((bytes <= MAX_BYTES)) || die "the binary has $bytes bytes, over the $MAX_BYTES limit"

name=itzamna-$version-x86_64
mkdir -p "$out"
install -m 0755 "$work/out/itzamna" "$out/$name"
(cd "$out" && sha256sum "$name" >SHA256SUMS)

printf 'Wrote %s (%s bytes, needs glibc %s or newer)\n' "$out/$name" "$bytes" "$glibc"
