// What every script shares: where the editor is and which browser drives it.
//
//   URL       address of the server      (default http://127.0.0.1:3000/)
//   BROWSER   `chrome` or `firefox`      (default chrome)
//   CHROME, FIREFOX   path to the browser
import puppeteer from 'puppeteer-core';

export const URL = process.env.URL ?? 'http://127.0.0.1:3000/';
export const firefox = process.env.BROWSER === 'firefox';

export const launch = () => puppeteer.launch(firefox
  ? {
      browser: 'firefox',
      executablePath: process.env.FIREFOX || '/usr/bin/firefox',
      headless: true,
      extraPrefsFirefox: { 'intl.accept_languages': 'en-US, en' },
    }
  : {
      executablePath: process.env.CHROME || '/usr/bin/google-chrome-stable',
      headless: true,
      args: ['--no-sandbox', '--disable-gpu', '--lang=en-US'],
    });

/** Viewport of a phone. Firefox has no touch or mobile emulation, only the size. */
export const phone = { width: 390, height: 844, ...(firefox ? {} : { isMobile: true, hasTouch: true }) };

export const settle = (ms = 400) => new Promise(r => setTimeout(r, ms));

const results = [];
export function check(name, pass, detail = '') {
  results.push(pass);
  console.log(`${pass ? 'PASS' : 'FAIL'}  ${name}${detail ? '  — ' + detail : ''}`);
}

/** Closes the browser, prints the summary and exits with the result. */
export async function finish(browser) {
  await browser.close();
  const failed = results.filter(r => !r).length;
  console.log(`\n${results.length - failed}/${results.length} passed`);
  process.exit(failed ? 1 : 0);
}
