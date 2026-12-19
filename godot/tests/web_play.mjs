// Plays the web build in a real browser: loads it, starts the full game (?autostart=founded),
// waits for the page to say it is playing, presses Space and saves a picture. Then it plays on
// long enough for the world to be kept, reloads the page, and checks the world is picked up
// where it was left (?autostart=carry_on).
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
const sleep = (seconds) => new Promise((done) => setTimeout(done, seconds * 1000));
await page.keyboard.press("Space");
await sleep(3);
await page.screenshot({ path: shot });

// The world is kept every ten seconds of play; give it one, and the browser time to store it.
await sleep(12);
await page.goto(new URL("index.html?autostart=carry_on", url).href, { waitUntil: "load" });
let carriedOnAt = null;
for (let second = 0; second < 90 && carriedOnAt === null; second++) {
  await sleep(1);
  carriedOnAt = await page.evaluate(() => window.eqCarriedOnAt ?? null);
}
await browser.close();
console.log(`state: ${state}; carried on at tick: ${carriedOnAt}; errors: ${errors.length}`);
for (const error of errors) console.log(`  ${error}`);
process.exit(state === "playing" && carriedOnAt > 0 && errors.length === 0 ? 0 : 1);
