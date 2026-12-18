import { expect, it } from "vitest";

import { transformSync } from "../index";

const source = `import { useEffect, useState } from "react";

export function DerivedState() {
  const [firstName] = useState("Taylor");
  const [lastName] = useState("Swift");
  const [fullName, setFullName] = useState("");
  useEffect(() => {
    setFullName(firstName + " " + lastName);
  }, [firstName, lastName]);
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

const failsAfterCapitalizedCall = `
  import { useReactTable } from "@tanstack/react-table";
  function Component({ value }) {
    Child(value);
    const table = useReactTable({});
    return <div>{table}</div>;
  }
`;

it("retains both diagnostics when a later pass stops", () => {
  const result = transformSync("input.tsx", failsAfterCapitalizedCall, {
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

it("rejects disabling hook validation with legacy options", () => {
  const result = transformSync("empty.js", "", {
    reactCompiler: { environment: { validateHooksUsage: false } },
  });
  expect(result.fatal).toBe(true);
  expect(result.errors[0].message).toContain("requires at least `bailout`");
  expect(result.errors[0].codeframe).toContain("aborted compilation of this file");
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
