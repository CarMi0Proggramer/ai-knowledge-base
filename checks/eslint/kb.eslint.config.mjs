// ESLint flat config fragment that enforces the KB rules that core ESLint can check.
// It adds no dependencies. Compose it with the project's own config, which supplies the parser
// (typescript-eslint, vue-eslint-parser) and the project rules:
//
//   import kbConfig from "<KB_HOME>/checks/eslint/kb.eslint.config.mjs";
//   export default [...kbConfig, ...projectConfig];
//
// Rules the core cannot express (typing, `node:` prefix, scope boundaries) are listed in checks/README.md.

const SOURCE_FILES = ["**/*.{js,jsx,mjs,cjs,ts,tsx,vue}"];

// ESLint flat config requires a default export, so the "named exports only" preference does not apply here.
export default [
  {
    files: SOURCE_FILES,
    rules: {
      // standards/software-creation-standards.md [MUST]
      "max-lines": ["error", { max: 500, skipBlankLines: false, skipComments: false }],
      // standards/naming-conventions.md [MUST]: no single-letter names, including loop counters.
      "id-length": ["error", { min: 2, properties: "never" }],
      // standards/function-parameters.md [SHOULD]: 3+ parameters use one object parameter.
      "max-params": ["warn", { max: 2 }],
      "no-restricted-syntax": [
        "warn",
        {
          selector: "SwitchStatement",
          message: "preferences/conditionals.md: prefer if/else or a lookup map over switch.",
        },
        {
          selector: "ExportDefaultDeclaration",
          message: "preferences/import-sentences.md: prefer named exports unless a default export is required.",
        },
      ],
    },
  },
];
