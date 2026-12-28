// Opens a page in a real browser: pictures, a print, keys, slow network, any script. Used by the smoke test and tools/verify.
// node tools/bench.mjs [url] [--uncapped] [--nojs] [--downloads=C:\\folder] [--cpu=4] [--net=slow] [--block=part-of-address] [--saver] [--vision=deuteranopia] [--chrome=--some-flag] [--keys=Tab,ArrowRight@ms] [--size=1440x900] [--dpr=2] [--shot=file.png@ms] [--pdf=file.pdf@ms] [--run=script@@ms] [--go=selector] [--until=answer@@script] [--reduced] [--forced]
import { spawn } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync, existsSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

const args = process.argv.slice(2);
const flag = (n, d) => (args.find((a) => a.startsWith(`--${n}=`)) ?? `--${n}=${d}`).split("=").slice(1).join("=");
const url = args.find((a) => !a.startsWith("--")) ?? "http://127.0.0.1:4173/";
const [w, h] = flag("size", "1440x900").split("x").map(Number);
const dpr = Number(flag("dpr", "2"));
const exe = [
  process.env.BROWSER_EXE,
  "C:/Program Files/Google/Chrome/Application/chrome.exe",
  "C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe",
].find((p) => p && existsSync(p));
const profile = mkdtempSync(join(tmpdir(), "atlas-bench-"));
const child = spawn(exe, [
  "--headless=new", "--remote-debugging-port=0", `--user-data-dir=${profile}`, "--no-first-run",
  "--enable-gpu", "--ignore-gpu-blocklist", "--enable-unsafe-webgpu", `--window-size=${w},${h}`,
  ...(args.includes("--uncapped") ? ["--disable-frame-rate-limit", "--disable-gpu-vsync"] : []),
  ...args.filter((a) => a.startsWith("--chrome=")).map((a) => a.slice(9)),
  "about:blank",
], { stdio: "ignore" });
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
// A browser that closes by itself would leave every question without an answer.
let done = false;
const lost = (why) => { if (!done) { console.error(`bench: ${why}`); child.kill(); process.exit(1); } };
child.on("exit", (code, signal) => lost(`the browser closed by itself, ${signal ?? `code ${code}`}`));
try {
  let page;
  for (let i = 0; i < 60 && !page; i++) {
    await sleep(200);
    // Chrome takes a free port and writes it down. Ports picked by us can meet when several windows are open.
    const port = existsSync(join(profile, "DevToolsActivePort")) && readFileSync(join(profile, "DevToolsActivePort"), "utf8").split("\n")[0];
    if (port) page = await fetch(`http://127.0.0.1:${port}/json`).then((r) => r.json()).then((l) => l.find((t) => t.type === "page")).catch(() => null);
  }
  if (!page) lost("the browser did not start in 12 seconds");
  const ws = new WebSocket(page.webSocketDebuggerUrl);
  ws.onclose = () => lost("the page was closed");
  await new Promise((r) => (ws.onopen = r));
  let id = 0;
  const wait = new Map();
  const logs = [];
  ws.onmessage = (m) => {
    const d = JSON.parse(m.data);
    if (d.id) wait.get(d.id)?.(d.result ?? d.error);
    if (d.method === "Log.entryAdded") logs.push(d.params.entry.text.slice(0, 300));
    if (d.method === "Runtime.exceptionThrown") logs.push("exception " + d.params.exceptionDetails.text);
    if (d.method === "Runtime.consoleAPICalled" && d.params.type !== "log") logs.push(d.params.args.map((a) => a.value ?? a.description).join(" ").slice(0, 300));
  };
  const send = (method, params = {}) => new Promise((r) => { wait.set(++id, r); ws.send(JSON.stringify({ id, method, params })); });
  const run = async (expression) => (await send("Runtime.evaluate", { expression, awaitPromise: true, returnByValue: true })).result?.value;
  await send("Page.enable"); await send("Runtime.enable"); await send("Log.enable");
  await send("Emulation.setDeviceMetricsOverride", { width: w, height: h, deviceScaleFactor: dpr, mobile: w < 600 });
  // A hidden window has no keyboard focus, and then links and fields do not tell that they got it.
  await send("Emulation.setFocusEmulationEnabled", { enabled: true });
  const media = [["--reduced", "prefers-reduced-motion", "reduce"], ["--forced", "forced-colors", "active"]].filter(([f]) => args.includes(f)).map(([, name, value]) => ({ name, value }));
  if (media.length) await send("Emulation.setEmulatedMedia", { features: media });
  // --cpu=4 slows the processor four times; --net=slow is a weak mobile network: 150 ms, 1.6 Mbit/s.
  await send("Emulation.setCPUThrottlingRate", { rate: Number(flag("cpu", "1")) });
  if (flag("net", "") === "slow") {
    await send("Network.enable");
    await send("Network.emulateNetworkConditions", { offline: false, latency: 150, downloadThroughput: 1.6e6 / 8, uploadThroughput: 0.75e6 / 8 });
  }
  // --block breaks the loading of matching files; --saver is a browser that asks to save data.
  if (flag("block", "")) {
    await send("Network.enable");
    await send("Network.setBlockedURLs", { urls: [`*${flag("block", "")}*`] });
  }
  if (flag("vision", "")) await send("Emulation.setEmulatedVisionDeficiency", { type: flag("vision", "") });
  if (args.includes("--saver")) await send("Emulation.setDataSaverOverride", { dataSaverEnabled: true });
  const downloads = flag("downloads", "");
  if (downloads) await send("Browser.setDownloadBehavior", { behavior: "allow", downloadPath: downloads.replaceAll("/", "\\") });
  if (args.includes("--nojs")) await send("Emulation.setScriptExecutionDisabled", { value: true });
  await send("Page.navigate", { url });
  const from = Date.now();
  const shot = async (file) => writeFileSync(file, Buffer.from((await send("Page.captureScreenshot", { format: "png" })).data, "base64"));
  const steps = args.filter((a) => a.startsWith("--shot=")).map((a) => a.slice(7).split("@")).map(([f, t]) => [f, Number(t)]).sort((a, b) => a[1] - b[1]);
  const clicks = args.filter((a) => a.startsWith("--run=")).map((a) => a.slice(6).split("@@")).map(([e, t]) => [e, Number(t)]);
  const key = async (k) => {
    const code = { Tab: 9, ArrowRight: 39, ArrowLeft: 37, Enter: 13 }[k];
    for (const type of ["rawKeyDown", "keyUp"]) await send("Input.dispatchKeyEvent", { type, key: k, code: k, windowsVirtualKeyCode: code });
    if (k === "Enter") await send("Input.dispatchKeyEvent", { type: "char", text: "\r" });
  };
  const keys = args.filter((a) => a.startsWith("--keys=")).map((a) => a.slice(7).split("@")).map(([k, t]) => [Number(t), async () => { for (const x of k.split(",")) await key(x); }]);
  // As a visitor would print it: A4, no backgrounds asked for.
  const paper = async (file) => writeFileSync(file, Buffer.from((await send("Page.printToPDF", { paperWidth: 8.27, paperHeight: 11.69, printBackground: false })).data, "base64"));
  const prints = args.filter((a) => a.startsWith("--pdf=")).map((a) => a.slice(6).split("@")).map(([f, t]) => [Number(t), () => paper(f)]);
  const all = [...prints, ...keys, ...steps.map(([f, t]) => [t, () => shot(f)]), ...clicks.map(([e, t]) => [t, async () => console.log("run", await run(e))])].sort((a, b) => a[0] - b[0]);
  // Follows a link the way a person does: the mouse comes, rests for a third of a second, then clicks.
  const go = flag("go", "");
  if (go) {
    let at;
    for (const end = Date.now() + 20000; Date.now() < end && !at; await sleep(250)) {
      at = await run(`(()=>{const e=document.querySelector(${JSON.stringify(go)});if(!e||document.readyState!=='complete')return;e.scrollIntoView({block:'center',behavior:'instant'});const r=e.getBoundingClientRect();return [r.x+r.width/2,r.y+r.height/2]})()`);
    }
    if (!at) lost(`no link ${go}`);
    const mouse = (type, more = {}) => send("Input.dispatchMouseEvent", { type, x: at[0], y: at[1], ...more });
    await sleep(Number(flag("rest", "1000")));
    await mouse("mouseMoved"); await sleep(350);
    await mouse("mousePressed", { button: "left", clickCount: 1 }); await mouse("mouseReleased", { button: "left", clickCount: 1 });
  }
  // Asks the page again and again until it gives this answer, half a minute at most. The page may change on the way.
  const until = args.find((a) => a.startsWith("--until="))?.slice(8);
  if (until) {
    const cut = until.indexOf("@@"), want = until.slice(0, cut), script = until.slice(cut + 2);
    let got;
    for (const end = Date.now() + 40000; Date.now() < end; await sleep(250)) {
      const now = await run(script);
      if (now !== undefined) got = now;
      if (got === want) break;
    }
    console.log("run", got);
  }
  for (const [t, f] of all) { await sleep(Math.max(0, t - (Date.now() - from))); await f(); }
  // Without scripts the page answers no questions, so nothing is asked.
  const paint = args.includes("--nojs") ? 0 : await run("(performance.getEntriesByName('first-contentful-paint')[0]?.startTime ?? 0).toFixed(0)");
  const cls = args.includes("--nojs") ? 0 : await run("new Promise(r=>{let s=0; new PerformanceObserver(l=>{for(const e of l.getEntries()) if(!e.hadRecentInput) s+=e.value}).observe({type:'layout-shift',buffered:true}); setTimeout(()=>r(s.toFixed(3)),100)})");
  console.log(JSON.stringify({ browser: exe.split("/").pop(), viewport: `${w}x${h}@${dpr}`, first_paint_ms: +paint, layout_shift: +cls, logs }, null, 1));
  done = true;
  await send("Browser.close");
} finally {
  done = true;
  await sleep(400);
  child.kill();
  await sleep(300);
  try { rmSync(profile, { recursive: true, force: true, maxRetries: 8, retryDelay: 150 }); } catch {}
}
