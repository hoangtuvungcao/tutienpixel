function createCapacitorConfig(baseConfig, env = process.env) {
  const production = String(env.APP_ENV || "").trim().toLowerCase() === "production";
  const configuredUrl = String(env.GAME_SERVER_URL || "").trim();

  if (production && !configuredUrl) {
    throw new Error("GAME_SERVER_URL must be set for a production mobile build.");
  }
  if (!configuredUrl) return { ...baseConfig };

  let parsedUrl;
  try {
    parsedUrl = new URL(configuredUrl);
  } catch {
    throw new Error("GAME_SERVER_URL must be an absolute HTTP(S) URL.");
  }
  if (!["http:", "https:"].includes(parsedUrl.protocol) || parsedUrl.username || parsedUrl.password) {
    throw new Error("GAME_SERVER_URL must be an HTTP(S) URL without embedded credentials.");
  }
  if (production && parsedUrl.protocol !== "https:") {
    throw new Error("Production mobile builds require an HTTPS GAME_SERVER_URL.");
  }

  const secure = parsedUrl.protocol === "https:";
  return {
    ...baseConfig,
    server: {
      ...baseConfig.server,
      url: configuredUrl,
      androidScheme: secure ? "https" : "http",
      cleartext: !secure,
    },
  };
}

module.exports = { createCapacitorConfig };
