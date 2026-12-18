// Plays the web build in a real browser: loads it, starts the full game (?autostart=founded),
// waits for the page to say it is playing, presses Space a few times, and saves a picture.
//
//   node godot/tests/web_play.mjs http://localhost:8090/ shot.png
//
// Needs puppeteer-core and Chrome. Fails on any error the game logs, or if it never plays.
import puppeteer from "puppeteer-core";

const [url, shot = "web.png"] = process.argv.slice(2);
const browser = await puppeteer.launch({
  executablePath: process.env.CHROME ?? "/usr/bin/google-chrome",
  headless: true,
  args: ["--no-sandbox", "--use-angle=swiftshader", "--enable-unsafe-swiftshader", "--window-size=1280,800"],
});
const page = await browser.newPage();
await page.setViewport({ width: 1280, height: 800 });
const errors = [];
page.on("console", (message) => {
  if (message.type() === "error") errors.push(message.text());
});
page.on("pageerror", (error) => errors.push(error.message));
await page.goto(new URL("index.html?autostart=founded", url).href, { waitUntil: "load" });
let state = null;
for (let second = 0; second < 90 && !state; second++) {
  await new Promise((done) => setTimeout(done, 1000));
  state = await page.evaluate(() => window.eqPlaying ?? null);
}
await page.keyboard.press("Space");
await new Promise((done) => setTimeout(done, 3000));
await page.screenshot({ path: shot });
await browser.close();
console.log(`state: ${state}; errors: ${errors.length}`);
for (const error of errors) console.log(`  ${error}`);
process.exit(state === "playing" && errors.length === 0 ? 0 : 1);
