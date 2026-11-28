const baseConfig = require("./capacitor.config.json");
const { createCapacitorConfig } = require("./mobile-server-config.cjs");

export default createCapacitorConfig(baseConfig, process.env);
