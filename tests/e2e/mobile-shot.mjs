// Captura o editor em larguras de celular e desktop, e exercita as gavetas.
import puppeteer from "puppeteer-core";

const OUT = process.env.OUT ?? "/tmp";
const URL = process.env.URL ?? "http://127.0.0.1:3000/";

const browser = await puppeteer.launch({
  executablePath: "/usr/bin/google-chrome-stable",
  args: ["--no-sandbox"],
});

async function shot(name, width, height, steps = async () => {}) {
  const page = await browser.newPage();
  await page.setViewport({ width, height, deviceScaleFactor: 2, isMobile: width < 600, hasTouch: width < 600 });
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
  await new Promise((r) => setTimeout(r, 400));
};

await shot("mobile-canvas", 390, 844);
await shot("mobile-palette", 390, 844, click('button[aria-label="Blocos"]'));
await shot("mobile-inspector", 390, 844, click('button[aria-label="Ajustes"]'));
await shot("desktop", 1440, 900);

await browser.close();
