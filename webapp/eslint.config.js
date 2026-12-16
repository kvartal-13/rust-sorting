import js from "@eslint/js";
import eslintReact from "@eslint-react/eslint-plugin";
import { defineConfig, globalIgnores } from "eslint/config";
import prettierConfig from "eslint-config-prettier";
import importX from "eslint-plugin-import-x";
import nodePlugin from "eslint-plugin-n";
import reactHooks from "eslint-plugin-react-hooks";
import reactRefresh from "eslint-plugin-react-refresh";
import globals from "globals";
import tseslint from "typescript-eslint";

const tsFiles = ["**/*.ts", "**/*.tsx"];
const jsAndTsFiles = ["**/*.{js,mjs,cjs,ts,tsx}"];

export default defineConfig([
  globalIgnores([
    "**/node_modules/**",
    "**/dist/**",
    "**/build/**",
    "**/coverage/**",
    "**/eslint.config.*",
    "**/*.yaml",
    "**/*.yml",
  ]),

  // Базовый JS + общие правила
  {
    ...js.configs.recommended,
    files: jsAndTsFiles,
  },
  {
    name: "webapp/common",
    files: jsAndTsFiles,
    languageOptions: {
      ecmaVersion: "latest",
      sourceType: "module",
      globals: {
        ...globals.browser,
      },
    },
    plugins: {
      "import-x": importX,
      n: nodePlugin,
    },
    rules: {
      "no-alert": "error",
      "no-console": ["error", { allow: ["info", "warn", "error"] }],
      "prefer-const": "error",
      eqeqeq: ["error", "smart"],
      curly: ["error", "all"],
      "no-restricted-syntax": [
        "error",
        {
          selector:
            'MetaProperty[meta.name="import"][property.name="meta"] > MemberExpression[property.name="env"]',
          message: 'Use `import { env } from "lib/env"` instead.',
        },
      ],
      "n/no-process-env": "error",
      "import-x/order": [
        "error",
        {
          "newlines-between": "always",
          alphabetize: { order: "asc", caseInsensitive: true },
          groups: [
            ["builtin", "external"],
            "internal",
            "parent",
            ["sibling", "index"],
          ],
        },
      ],
      "no-irregular-whitespace": [
        "error",
        { skipTemplates: true, skipStrings: true },
      ],
    },
  },

  // TypeScript
  {
    name: "webapp/typescript",
    files: tsFiles,
    extends: [
      tseslint.configs.strictTypeChecked,
      tseslint.configs.stylisticTypeChecked,
    ],
    languageOptions: {
      parserOptions: {
        projectService: true,
        tsconfigRootDir: import.meta.dirname,
      },
    },
    rules: {
      "@typescript-eslint/consistent-type-assertions": "error",
      "@typescript-eslint/no-unused-vars": [
        "warn",
        {
          argsIgnorePattern: "^_",
          varsIgnorePattern: "^_",
          caughtErrorsIgnorePattern: "^_",
          ignoreRestSiblings: true,
        },
      ],
      "@typescript-eslint/explicit-function-return-type": "off",
      "@typescript-eslint/strict-boolean-expressions": "error",
      "@typescript-eslint/restrict-template-expressions": "off",
      "@typescript-eslint/prefer-nullish-coalescing": "off",
      "@typescript-eslint/only-throw-error": "error",
      "@typescript-eslint/no-require-imports": "error",
    },
  },

  // React, Hooks и Vite Fast Refresh
  {
    name: "webapp/react",
    files: ["**/*.tsx"],
    extends: [eslintReact.configs["recommended-type-checked"]],
    plugins: {
      "react-refresh": reactRefresh,
    },
    rules: {
      "react-refresh/only-export-components": [
        "warn",
        { allowConstantExport: true },
      ],
    },
  },
  {
    name: "webapp/hooks",
    files: tsFiles,
    plugins: {
      "react-hooks": reactHooks,
    },
    rules: {
      ...reactHooks.configs.recommended.rules,
    },
  },

  // Конфиги и скрипты (Vite config и т.д.)
  {
    name: "webapp/config-scripts",
    files: ["**/*.config.*", "scripts/**/*.{js,mjs,cjs,ts}"],
    extends: [tseslint.configs.disableTypeChecked],
    languageOptions: {
      globals: {
        ...globals.node,
      },
    },
  },

  // Prettier всегда в самом конце
  prettierConfig,
]);
