import type { Configuration } from 'webpack';

import { rules } from './webpack.rules';
import { plugins } from './webpack.plugins';

export const mainConfig: Configuration = {
  /**
   * This is the main entry point for your application, it's the first file
   * that runs in the main process.
   */
  entry: './src/main.ts',
  experiments: {
    // Enable the built-in CSS support of webpack
    css: true,
  },
  // Put your normal webpack config below here
  module: {
    rules: [
      {
        test: /\.css$/i,
        type: 'css/auto',
        use: ['postcss-loader'],
      },
    ],
    // rules: [
    //   {
    //     test: /\.css$/i,
    //     // `css/auto` treats `*.module.css` files as CSS modules and all other files as regular CSS
    //     type: "css/auto",
    //     use: [
    //       {
    //         loader: "postcss-loader",
    //         options: {
    //           postcssOptions: {
    //             plugins: [
    //               [
    //                 "postcss-preset-env",
    //                 {
    //                   // Options
    //                 },
    //               ],
    //             ],
    //           },
    //         },
    //       },
    //     ],
    //   },
    // ],
  },
  plugins,
  resolve: {
    extensions: ['.js', '.ts', '.jsx', '.tsx', '.css', '.json'],
  },
};
