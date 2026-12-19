// Plays the web build in a real browser: loads it, starts the full game (?autostart=founded),
// waits for the page to say it is playing, presses Space and saves a picture. Then it plays on
// a little, opens the journal (which keeps the world), reloads the page, and checks the world is picked up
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

// Opening the journal keeps the world. Play a little first, so it isn't the world as it began.
await sleep(5);
await page.keyboard.press("Tab");
let keptAt = 0;
for (let second = 0; second < 60 && !(keptAt > 0); second++) {
  await sleep(1);
  keptAt = await page.evaluate(() => window.eqKeptAt ?? 0);
}
await sleep(3); // for the browser to store it
await page.goto(new URL("index.html?autostart=carry_on", url).href, { waitUntil: "load" });
let carriedOnAt = null;
for (let second = 0; second < 90 && carriedOnAt === null; second++) {
  await sleep(1);
  carriedOnAt = await page.evaluate(() => window.eqCarriedOnAt ?? null);
}
await browser.close();
console.log(`state: ${state}; kept at tick ${keptAt}, carried on at tick ${carriedOnAt}; errors: ${errors.length}`);
for (const error of errors) console.log(`  ${error}`);
process.exit(state === "playing" && keptAt > 0 && carriedOnAt === keptAt && errors.length === 0 ? 0 : 1);
