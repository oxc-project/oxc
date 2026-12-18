// https://github.com/oxc-project/oxc/issues/31611
// `import`/`export` declarations below the top level are invalid in TypeScript,
// same as JavaScript: tsc reports TS1233/TS1232 for these.
{ export {} }

function f() {
  import x from 'y';
}
