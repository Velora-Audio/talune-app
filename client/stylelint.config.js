export default {
  extends: ['stylelint-config-modern'],
  ignoreFiles: ['dist/**', 'node_modules/**', 'src/styles/tokens.css', 'src/styles/fonts.css'],
  rules: {
    'declaration-no-important': true,
    'block-no-empty': true,
    'shorthand-property-no-redundant-values': true,
  },
};
