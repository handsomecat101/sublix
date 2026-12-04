//! Minimal ambient declarations for Node built-in test runner & assert/strict
//! so `src/views/lab/agentStudio/__tests__/*.test.ts` typechecks under `tsconfig.json`
//! (`"include": ["src"]` without `@types/node`).

declare module "node:test" {
  export type TestContext = {
    name: string;
  };
  export type TestFn = (t: TestContext) => void | Promise<void>;
  export function test(name: string, fn: TestFn): void;
  export default test;
}

declare module "node:assert/strict" {
  const assert: {
    ok(value: unknown, message?: string | Error): asserts value;
    equal<T>(actual: unknown, expected: T, message?: string | Error): asserts actual is T;
    notEqual(actual: unknown, expected: unknown, message?: string | Error): void;
    deepEqual<T>(actual: unknown, expected: T, message?: string | Error): asserts actual is T;
    doesNotThrow(fn: () => unknown, message?: string | Error): void;
    throws(fn: () => unknown, message?: string | Error): void;
    rejects(fn: Promise<unknown> | (() => Promise<unknown>), message?: string | Error): Promise<void>;
  };
  export default assert;
}
