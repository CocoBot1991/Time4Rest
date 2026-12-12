import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import { setImmediate } from "node:timers/promises";
import ts from "typescript";
import * as shortcut from "../src/scripts/shortcut.ts";

const { outputText } = ts.transpileModule(
  readFileSync(new URL("../src/scripts/settings.ts", import.meta.url), "utf8"),
  { compilerOptions: { target: ts.ScriptTarget.ES2022, module: ts.ModuleKind.CommonJS } },
);
const runSettings = new Function("require", "exports", "document", "window", "navigator",
  "HTMLInputElement", outputText);
const initialConfig = {
  cycle_minutes: 45, edge: "top", thickness_px: 4, opacity: 0.85, overtime_effect: "glow",
  launch_at_login: false, reset_shortcut: shortcut.DEFAULT_RESET_SHORTCUT,
  toggle_hide_shortcut: shortcut.DEFAULT_TOGGLE_HIDE_SHORTCUT, sleep_reset_threshold_sec: 300,
};

class Events {
  listeners = [];
  addEventListener(type, handler, capture = false) { this.listeners.push({ type, handler, capture }); }
  removeEventListener(type, handler, capture = false) {
    this.listeners = this.listeners.filter((entry) =>
      entry.type !== type || entry.handler !== handler || entry.capture !== capture);
  }
  send(type, fields = {}) {
    let stopped = false;
    const event = {
      target: this, preventDefault() {}, stopPropagation() { stopped = true; },
      ...fields,
    };
    for (const entry of [...this.listeners].sort((a, b) => Number(b.capture) - Number(a.capture))) {
      if (entry.type === type) entry.handler(event);
      if (stopped) break;
    }
  }
}

async function setup({ start = async () => {}, save = async (config) => config } = {}) {
  const doc = Object.assign(new Events(), { hidden: false, hasFocus: () => true });
  class Element extends Events {
    dataset = {};
    classList = { add() {}, toggle() {} };
    setAttribute() {}
    focus() { doc.activeElement = this; }
    replaceChildren() {}
  }
  const elements = new Map();
  const byId = (id) => {
    if (!elements.has(id)) elements.set(id, new Element());
    return elements.get(id);
  };
  const buttons = ["reset_shortcut", "toggle_hide_shortcut"].map((key) =>
    Object.assign(new Element(), { dataset: { shortcut: key } }));
  const timers = new Map();
  let timerId = 0;
  const win = Object.assign(new Events(), {
    setTimeout: (callback) => { timers.set(++timerId, callback); return timerId; },
    clearTimeout: (id) => timers.delete(id),
  });
  Object.assign(doc, {
    getElementById: byId, createElement: () => new Element(),
    querySelectorAll: (selector) => selector === ".shortcut-record" ? buttons : [],
  });

  let capture;
  let nativeEnded;
  let closed = 0;
  const statuses = [];
  const updates = [];
  const ipc = {
    onTick: async () => {},
    onConfigChanged: async () => {},
    onShortcutCaptured: async (listener) => { capture = listener; },
    onShortcutRecordingEnded: async (listener) => { nativeEnded = listener; },
    api: {
      getConfig: async () => ({ ...initialConfig }),
      getState: async () => ({ today_rest_count: 0 }),
      getShortcutStatus: async () => ({}),
      hideSettingsWindow: async () => { closed++; },
      setShortcutRecording: async (recording, session) => {
        statuses.push([recording, session]);
        if (recording) await start(session);
      },
      updateConfig: async (config) => {
        updates.push(config);
        return save(config);
      },
    },
  };
  runSettings((module) => module === "./ipc" ? ipc : shortcut, {}, doc, win,
    { platform: "MacIntel" }, class Input {});
  await setImmediate();

  return {
    doc, win, buttons, statuses, updates, byId, get closed() { return closed; },
    capture: (session, accelerator) => capture({ session, accelerator }),
    nativeEnded: (session) => nativeEnded(session),
    key(code, modifiers = {}) {
      doc.send("keydown", { code, key: code, ...modifiers });
    },
    async flushSaves() {
      const queue = [...timers.values()];
      timers.clear();
      queue.forEach((callback) => callback());
      await setImmediate();
    },
  };
}

test("Esc ends even a pending start and a late acknowledgement does not re-enter recording", async () => {
  let acknowledge;
  const panel = await setup({ start: () => new Promise((resolve) => { acknowledge = resolve; }) });
  panel.buttons[0].send("click");
  await setImmediate();
  panel.key("Escape");
  assert.deepEqual(panel.statuses, [[true, 1], [false, 1]]);
  acknowledge();
  await setImmediate();
  panel.key("KeyF", { metaKey: true });
  await panel.flushSaves();
  assert.equal(panel.updates.length, 0);
  assert.equal(panel.closed, 0);
});

test("blur, visibility, renderer unload and the close button each end recording", async (t) => {
  const cases = {
    "window blur": (panel) => panel.win.send("blur"),
    "button focusout": (panel) => panel.doc.send("focusout", { target: panel.buttons[0] }),
    "document hidden": (panel) => { panel.doc.hidden = true; panel.doc.send("visibilitychange"); },
    "renderer unload": (panel) => panel.win.send("pagehide"),
    "close button": (panel) => panel.byId("close-settings").send("click"),
  };
  for (const [name, end] of Object.entries(cases)) {
    await t.test(name, async () => {
      const panel = await setup();
      panel.buttons[0].send("click");
      await setImmediate();
      end(panel);
      assert.deepEqual(panel.statuses, [[true, 1], [false, 1]]);
      assert.equal(panel.buttons[0].textContent, "录制");
    });
  }
});

test("slot switch discards the old capture and late native cancellation", async () => {
  const panel = await setup();
  panel.buttons[0].send("click");
  await setImmediate();
  panel.buttons[1].send("click");
  await setImmediate();
  panel.capture(1, "Control+Shift+F7");
  panel.nativeEnded(1);
  assert.deepEqual(panel.statuses, [[true, 1], [false, 1], [true, 2]]);
  panel.capture(2, "Control+Shift+F8");
  await panel.flushSaves();
  assert.deepEqual(panel.statuses.at(-1), [false, 2]);
  assert.deepEqual(panel.updates, [{ ...initialConfig, toggle_hide_shortcut: "Control+Shift+F8" }]);
});

test("single and Shift-only keys, repeats and Option character input keep recording", async () => {
  const panel = await setup();
  panel.buttons[0].send("click");
  await setImmediate();
  panel.key("KeyE");
  panel.key("KeyE", { shiftKey: true });
  panel.key("KeyE", { altKey: true, key: "Dead" });
  panel.key("KeyE", { metaKey: true, repeat: true });
  assert.deepEqual(panel.statuses, [[true, 1]]);
  panel.key("KeyE", { metaKey: true, altKey: true });
  await panel.flushSaves();
  assert.deepEqual(panel.statuses.at(-1), [false, 1]);
  assert.equal(panel.updates[0].reset_shortcut, "CommandOrControl+Alt+E");
});

test("a rejected save restores the displayed shortcut", async () => {
  const panel = await setup({ save: async () => { throw "两个操作不能使用相同快捷键。"; } });
  panel.buttons[1].send("click");
  await setImmediate();
  panel.capture(1, initialConfig.reset_shortcut);
  await panel.flushSaves();
  assert.equal(panel.byId("toggle-shortcut").value, initialConfig.toggle_hide_shortcut);
  assert.match(panel.byId("shortcut-record-hint").textContent, /相同快捷键/);
  assert.deepEqual(panel.statuses.at(-1), [false, 1]);
});
