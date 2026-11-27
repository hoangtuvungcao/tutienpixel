import nativeConfig from '../mobile/capacitor.config.json';

const capacitorConfig = {
  ...nativeConfig,
  webDir: '../dist/mobile/www',
  plugins: {
    SplashScreen: {
      launchShowDuration: 1500,
      backgroundColor: '#171310'
    }
  }
};

export default capacitorConfig;
