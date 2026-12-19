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
  for (const panicThreshold of ["none", "all_errors"] as const) {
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
    expect(lint.errors).toMatchObject([{ code: { name: category } }]);
    const build = run("client");
    expect(build.errors).toEqual(lint.errors);
    expect(build.fatal).toBe(false);
    expect(build.code).toContain("react/compiler-runtime");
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
