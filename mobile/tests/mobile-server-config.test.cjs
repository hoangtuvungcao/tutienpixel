const assert = require("node:assert/strict");
const { test } = require("node:test");
const baseConfig = require("../capacitor.config.json");
const { createCapacitorConfig } = require("../mobile-server-config.cjs");

test("development mobile config retains its emulator URL by default", () => {
  assert.equal(createCapacitorConfig(baseConfig, {}).server.url, "http://10.0.2.2:3001/?choi");
});

test("production config requires HTTPS and disables Android cleartext", () => {
  const config = createCapacitorConfig(baseConfig, {
    APP_ENV: "production",
    GAME_SERVER_URL: "https://game.example.test/?choi",
  });
  assert.equal(config.server.url, "https://game.example.test/?choi");
  assert.equal(config.server.androidScheme, "https");
  assert.equal(config.server.cleartext, false);
});

test("production config rejects missing, insecure, malformed, and credentialed URLs", () => {
  for (const env of [
    { APP_ENV: "production" },
    { APP_ENV: "production", GAME_SERVER_URL: "http://game.example.test" },
    { APP_ENV: "production", GAME_SERVER_URL: "not a URL" },
    { APP_ENV: "production", GAME_SERVER_URL: "https://user:secret@game.example.test" },
  ]) {
    assert.throws(() => createCapacitorConfig(baseConfig, env));
  }
});
