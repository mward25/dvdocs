import type { Configuration } from 'webpack';

import { rules as baseRules } from './webpack.rules';
import { plugins } from './webpack.plugins';

const rules = baseRules.filter((rule) => {
  const test = (rule as { test?: unknown })?.test?.toString() ?? '';
  if (test.includes('native_modules')) return false;
  if (test.includes('node_modules')) return false;
  return true;
});

rules.push({
  test: /\.css$/,
  sideEffects: true,
  use: [{ loader: 'style-loader' }, { loader: 'css-loader' }],
});

export const rendererConfig: Configuration = {
  module: {
    rules,
  },
  plugins,
  resolve: {
    extensions: ['.js', '.ts', '.jsx', '.tsx', '.css'],
  },
};
