// Answers like GitHub does during a sign-in, for a server built with the
// `fake-github` feature. Whoever `who` names is who signs in next.
import { createServer } from 'node:http';

export const github = { who: { id: 1, login: 'ana' }, cancel: false, down: false };

export function startGitHub(port = Number(process.env.FAKE_GITHUB_PORT ?? 4010)) {
  const codes = new Map();
  const server = createServer(async (request, response) => {
    const url = new globalThis.URL(request.url, `http://127.0.0.1:${port}`);
    const json = body => {
      response.setHeader('content-type', 'application/json');
      response.end(JSON.stringify(body));
    };
    if (url.pathname === '/login/oauth/authorize') {
      const back = new globalThis.URL(url.searchParams.get('redirect_uri'));
      back.searchParams.set('state', url.searchParams.get('state'));
      if (github.cancel) back.searchParams.set('error', 'access_denied');
      else {
        const code = `code-${codes.size}`;
        codes.set(code, github.who);
        back.searchParams.set('code', code);
      }
      response.writeHead(302, { location: back.href }).end();
    } else if (github.down) {
      response.writeHead(503).end();
    } else if (url.pathname === '/login/oauth/access_token') {
      let form = '';
      for await (const chunk of request) form += chunk;
      const code = new URLSearchParams(form).get('code');
      json(codes.has(code) ? { access_token: code } : { error: 'bad_verification_code' });
    } else if (url.pathname === '/user') {
      json(codes.get(request.headers.authorization.replace('Bearer ', '')));
    } else response.writeHead(404).end();
  });
  return new Promise(resolve => server.listen(port, '127.0.0.1', () => resolve(server)));
}
