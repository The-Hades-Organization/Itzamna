// Captures the editor at phone and desktop widths, and exercises the drawers.
import { URL, launch, phone, settle } from "./browser.mjs";

const OUT = process.env.OUT ?? "/tmp";

const browser = await launch();

async function shot(name, width, height, steps = async () => {}) {
  const page = await browser.newPage();
  await page.setViewport({ ...(width < 600 ? phone : {}), width, height, deviceScaleFactor: 2 });
  await page.goto(URL, { waitUntil: "networkidle0" });
  await steps(page);
  await page.screenshot({ path: `${OUT}/${name}.png` });
  const report = await page.evaluate(() => ({
    overflow: document.documentElement.scrollWidth > window.innerWidth + 1,
    scrollWidth: document.documentElement.scrollWidth,
    innerWidth: window.innerWidth,
    blocks: document.querySelectorAll("[data-pb-block]").length,
  }));
  console.log(name.padEnd(22), JSON.stringify(report));
  await page.close();
}

const click = (sel) => async (page) => {
  await page.waitForSelector(sel);
  await page.click(sel);
  await settle();
};

await shot("mobile-canvas", 390, 844);
await shot("mobile-palette", 390, 844, click('[data-pb="open-palette"]'));
await shot("mobile-inspector", 390, 844, click('[data-pb="open-inspector"]'));
await shot("desktop", 1440, 900);

await browser.close();
