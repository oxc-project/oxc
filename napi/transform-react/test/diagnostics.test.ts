import { expect, it } from "vitest";

import { transformSync, type ReactCompilerOptions } from "../index";

const source = `import { useEffect, useState } from "react";

export function DerivedState() {
  const [firstName] = useState("Taylor");
  const [lastName] = useState("Swift");
  const [fullName, setFullName] = useState("");
  useEffect(() => {
    setFullName(firstName + " " + lastName);
  }, [firstName, lastName]);
  useEffect(() => console.log(firstName), [lastName]);
  return <div>{fullName}</div>;
}

export function WithTry() {
  try {
    return <div />;
  } catch {
    return null;
  }
}

export function WithNestedComponent() {
  function Nested() {
    return <div />;
  }
  return <Nested />;
}
`;

function compile(reactCompiler: ReactCompilerOptions, input = source) {
  return transformSync("input.tsx", input, { reactCompiler });
}

it.each([
  ["StaticComponents", "validateStaticComponents"],
  ["EffectSetState", "validateNoSetStateInEffects"],
  ["ErrorBoundaries", "validateNoJsxInTryStatements"],
  ["EffectDerivationsOfState", "validateNoDerivedComputationsInEffectsExp"],
] as const)("%s agrees across lint and client builds with its legacy flag", (category, flag) => {
  for (const panicThreshold of ["none", "critical_errors", "all_errors"] as const) {
    const run = (outputMode: "lint" | "client") =>
      transformSync("input.tsx", source, {
        reactCompiler: {
          outputMode,
          environment: { [flag]: true },
          reportDiagnostics: true,
          panicThreshold,
        },
      });

    const lint = run("lint");
    expect(lint.fatal).toBe(false);
    expect(lint.errors).toMatchObject([{ code: { name: category }, severity: "Warning" }]);
    expect(lint.errors[0].codeframe).not.toContain("skipped optimizing");
    const build = run("client");
    expect(build.errors).toEqual(lint.errors);
    expect(build.fatal).toBe(false);
    expect(build.code).not.toBe("");
  }
});

const tableWithEarlierFindings = `
  import { useMemo } from "react";
  import { useReactTable } from "@tanstack/react-table";
  function Component({ value }) {
    Child(value);
    useMemo(() => value + 1, [value]);
    const table = useReactTable({});
    return <div>{table}</div>;
  }
`;

it("retains both diagnostics when a later pass stops", () => {
  const result = transformSync("input.tsx", tableWithEarlierFindings, {
    reactCompiler: {
      environment: { validateNoCapitalizedCalls: [] },
      panicThreshold: "critical_errors",
    },
  });
  expect(result.fatal).toBe(true);
  expect(result.errors.map((d) => d.code?.name)).toEqual([
    "CapitalizedCalls",
    "IncompatibleLibrary",
  ]);
});

it.each([
  [{ environment: { validateHooksUsage: false } }, "bailout"],
  [{ diagnostics: { Hooks: "warn" } }, "bailout"],
  [{ diagnostics: { Hooks: "error" } }, "bailout"],
] as const)("rejects %j below the minimum level", (options, minimum) => {
  const result = compile(options as never, "");
  expect(result.fatal).toBe(true);
  expect(result.errors[0].message).toContain(`requires at least \`${minimum}\``);
  expect(result.errors[0].codeframe).toContain("aborted compilation of this file");
});

it("rejects an override for Config", () => {
  // @ts-expect-error Config is not a configurable category.
  const result = compile({ diagnostics: { Config: "error" } });
  expect(result.fatal).toBe(true);
  expect(result.errors[0].message).toContain("Remove Config from diagnostics");
});

it("limits the purity exemption to the async component and its callbacks", () => {
  const result = transformSync(
    "input.jsx",
    `async function Server({items}) { return <div>{items.map(() => Math.random())}</div>; }
     function Client() { return <div>{Date.now()}</div>; }
     async function useClock() { "use memo"; return Date.now(); }`,
    {
      reactCompiler: {
        environment: { validateNoImpureFunctionsInRender: true },
        reportDiagnostics: true,
        reportCompilationOutcomes: true,
      },
    },
  );
  expect(result.compilationOutcomes?.map((o) => o.kind)).toEqual([
    "compiled",
    "bailout",
    "bailout",
  ]);
  expect(result.errors.map((d) => d.code?.name)).toEqual(["Purity", "Purity"]);
});

it.each([
  { directive: "", ignoreUseNoForget: false, fatal: true },
  { directive: '"use no memo";', ignoreUseNoForget: false, fatal: false },
  { directive: '"use no memo";', ignoreUseNoForget: true, fatal: true },
])(
  "only an honored function opt-out prevents escalation (%j)",
  ({ directive, ignoreUseNoForget, fatal }) => {
    const result = transformSync(
      "input.tsx",
      source.replace("DerivedState() {", `DerivedState() { ${directive}`),
      {
        reactCompiler: {
          environment: {
            validateNoSetStateInEffects: true,
            validateNoDerivedComputationsInEffects: true,
          },
          panicThreshold: "all_errors",
          reportDiagnostics: true,
          ignoreUseNoForget,
          reportCompilationOutcomes: true,
        },
      },
    );
    expect(result.fatal).toBe(fatal);
    expect(result.code === "").toBe(fatal);
    expect(result.compilationOutcomes?.map((outcome) => outcome.kind)).toEqual(
      fatal ? ["bailout"] : ["optedOut", "compiled", "compiled"],
    );
    expect(
      result.errors.find((d) => d.code?.name === "EffectDerivationsOfState")?.codeframe,
    ).toContain(fatal ? "aborted compilation of this file" : "skipped optimizing this component");
    expect(result.errors).toHaveLength(2);
    expect(result.errors.map((d) => d.code?.name)).toEqual(
      expect.arrayContaining(["EffectDerivationsOfState", "EffectSetState"]),
    );
  },
);

it.each([
  ["none", false, "skipped optimizing this file"],
  ["critical_errors", true, "aborted compilation of this file"],
] as const)(
  "explains the file impact of a blocklisted import at %s",
  (panicThreshold, fatal, note) => {
    const result = transformSync("input.tsx", source, {
      reactCompiler: {
        environment: { validateBlocklistedImports: ["react"] },
        reportDiagnostics: true,
        panicThreshold,
      },
    });
    expect(result.fatal).toBe(fatal);
    expect(result.errors[0].message).toBe("Import from a blocklisted module");
    expect(result.errors[0].codeframe).toContain(note);
  },
);

it.each([
  ["ignore", [], []],
  ["warn", ["Warning"], []],
  ["error", ["Error"], ["all_errors"]],
  ["bailout", ["Error"], ["all_errors", "critical_errors"]],
] as const)("EffectSetState: %s", (policy, severities, fatalThresholds) => {
  for (const panicThreshold of ["none", "critical_errors", "all_errors"] as const) {
    const result = compile({
      diagnostics: { EffectSetState: policy },
      environment: { validateNoSetStateInEffects: false, validateNoJsxInTryStatements: true },
      panicThreshold,
      reportDiagnostics: false,
      reportCompilationOutcomes: true,
    });
    const fatal = fatalThresholds.some((threshold) => threshold === panicThreshold);
    expect(result.fatal, panicThreshold).toBe(fatal);
    expect(result.code === "").toBe(fatal);
    expect(result.errors).toMatchObject(
      severities.map((severity) => ({ code: { name: "EffectSetState" }, severity })),
    );
    const first = policy === "bailout" ? "bailout" : "compiled";
    expect(result.compilationOutcomes?.map((o) => o.kind)).toEqual(
      fatal ? ["bailout"] : [first, "compiled", "compiled"],
    );
    if (policy !== "ignore") {
      const frame = result.errors[0].codeframe;
      expect(frame?.includes("aborted compilation")).toBe(fatal);
      expect(frame?.includes("skipped optimizing")).toBe(!fatal && policy === "bailout");
    }
  }
});

it("keeps optional checks off with an empty policy map", () => {
  const input = "function Clock() { return <div>{Format(Date.now())}</div>; }";
  const environment = { validateNoImpureFunctionsInRender: true, validateNoCapitalizedCalls: [] };
  const legacy = compile({ environment, reportDiagnostics: true }, input);
  expect(legacy.errors.map((d) => d.code?.name)).toEqual(["CapitalizedCalls", "Purity"]);
  expect(compile({ environment, diagnostics: {} }, input).errors).toEqual([]);
});

it.each(["none", "all_errors"] as const)("first bailout under %s", (threshold) => {
  const result = compile(
    {
      diagnostics: { VoidUseMemo: "error", CapitalizedCalls: "error" },
      environment: { validateNoCapitalizedCalls: ["Child"] },
      reportCompilationOutcomes: true,
      panicThreshold: threshold,
    },
    tableWithEarlierFindings,
  );
  expect(result.errors.map((d) => d.code?.name)).toEqual(["VoidUseMemo", "IncompatibleLibrary"]);
  const escalated = threshold === "all_errors";
  const [memo, library] = result.errors;
  expect(result.fatal).toBe(escalated);
  expect(result.compilationOutcomes?.[0].reason).toBe(escalated ? memo.message : library.message);
});

it.each([
  [undefined, "off", "Values derived from props and state", "missing/extra"],
  [true, "missing-only", "You might not need an effect", "missing"],
] as const)("effect checks (experimental: %s, %s)", (experimental, filter, derived, deps) => {
  const result = compile({
    diagnostics: { EffectDerivationsOfState: "warn", EffectExhaustiveDependencies: "warn" },
    environment: {
      validateNoDerivedComputationsInEffectsExp: experimental,
      validateExhaustiveEffectDependencies: filter,
    },
  });
  expect(result.errors.map((d) => d.message)).toEqual([
    expect.stringContaining(derived),
    `Found ${deps} effect dependencies`,
  ]);
});
