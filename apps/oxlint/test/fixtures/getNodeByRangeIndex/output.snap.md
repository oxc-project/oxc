# Exit code
1

# stdout
```
  x getNode-plugin(getNode): type: Program
   ,-[files/ambient.d.ts:1:1]
 1 | // `TSModuleDeclaration` nodes where optional visitor-key fields are `undefined`:
   : ^
 2 | // `attributes` is `undefined` for ambient modules without a `with` clause,
   `----

  x getNode-plugin(getNode): type: Program
   ,-[files/ambient.d.ts:4:1]
 3 | // `body` is `undefined` for bodyless ambient modules.
 4 | 
   : ^
 5 | declare module "foo" {
   `----

  x getNode-plugin(getNode): type: TSModuleDeclaration
   ,-[files/ambient.d.ts:5:1]
 4 | 
 5 | declare module "foo" {
   : ^
 6 |   export const bar: 1;
   `----

  x getNode-plugin(getNode): type: TSModuleDeclaration
   ,-[files/ambient.d.ts:5:7]
 4 | 
 5 | declare module "foo" {
   :       ^
 6 |   export const bar: 1;
   `----

  x getNode-plugin(getNode): type: TSModuleDeclaration
   ,-[files/ambient.d.ts:5:8]
 4 | 
 5 | declare module "foo" {
   :        ^
 6 |   export const bar: 1;
   `----

  x getNode-plugin(getNode): type: TSModuleDeclaration
   ,-[files/ambient.d.ts:5:9]
 4 | 
 5 | declare module "foo" {
   :         ^
 6 |   export const bar: 1;
   `----

  x getNode-plugin(getNode): type: TSModuleDeclaration
   ,-[files/ambient.d.ts:5:14]
 4 | 
 5 | declare module "foo" {
   :              ^
 6 |   export const bar: 1;
   `----

  x getNode-plugin(getNode): type: TSModuleDeclaration
   ,-[files/ambient.d.ts:5:15]
 4 | 
 5 | declare module "foo" {
   :               ^
 6 |   export const bar: 1;
   `----

  x getNode-plugin(getNode): type: Literal
   ,-[files/ambient.d.ts:5:16]
 4 | 
 5 | declare module "foo" {
   :                ^
 6 |   export const bar: 1;
   `----

  x getNode-plugin(getNode): type: Literal
   ,-[files/ambient.d.ts:5:20]
 4 | 
 5 | declare module "foo" {
   :                    ^
 6 |   export const bar: 1;
   `----

  x getNode-plugin(getNode): type: TSModuleDeclaration
   ,-[files/ambient.d.ts:5:21]
 4 | 
 5 | declare module "foo" {
   :                     ^
 6 |   export const bar: 1;
   `----

  x getNode-plugin(getNode): type: TSModuleBlock
   ,-[files/ambient.d.ts:5:22]
 4 | 
 5 | declare module "foo" {
   :                      ^
 6 |   export const bar: 1;
   `----

  x getNode-plugin(getNode): type: TSModuleBlock
   ,-[files/ambient.d.ts:5:23]
 4 | 
 5 | declare module "foo" {
   :                       ^
 6 |   export const bar: 1;
   `----

  x getNode-plugin(getNode): type: TSModuleBlock
   ,-[files/ambient.d.ts:6:2]
 5 | declare module "foo" {
 6 |   export const bar: 1;
   :  ^
 7 | }
   `----

  x getNode-plugin(getNode): type: ExportNamedDeclaration
   ,-[files/ambient.d.ts:6:3]
 5 | declare module "foo" {
 6 |   export const bar: 1;
   :   ^
 7 | }
   `----

  x getNode-plugin(getNode): type: ExportNamedDeclaration
   ,-[files/ambient.d.ts:6:8]
 5 | declare module "foo" {
 6 |   export const bar: 1;
   :        ^
 7 | }
   `----

  x getNode-plugin(getNode): type: ExportNamedDeclaration
   ,-[files/ambient.d.ts:6:9]
 5 | declare module "foo" {
 6 |   export const bar: 1;
   :         ^
 7 | }
   `----

  x getNode-plugin(getNode): type: VariableDeclaration
   ,-[files/ambient.d.ts:6:10]
 5 | declare module "foo" {
 6 |   export const bar: 1;
   :          ^
 7 | }
   `----

  x getNode-plugin(getNode): type: VariableDeclaration
   ,-[files/ambient.d.ts:6:14]
 5 | declare module "foo" {
 6 |   export const bar: 1;
   :              ^
 7 | }
   `----

  x getNode-plugin(getNode): type: VariableDeclaration
   ,-[files/ambient.d.ts:6:15]
 5 | declare module "foo" {
 6 |   export const bar: 1;
   :               ^
 7 | }
   `----

  x getNode-plugin(getNode): type: Identifier
   ,-[files/ambient.d.ts:6:16]
 5 | declare module "foo" {
 6 |   export const bar: 1;
   :                ^
 7 | }
   `----

  x getNode-plugin(getNode): type: Identifier
   ,-[files/ambient.d.ts:6:18]
 5 | declare module "foo" {
 6 |   export const bar: 1;
   :                  ^
 7 | }
   `----

  x getNode-plugin(getNode): type: TSTypeAnnotation
   ,-[files/ambient.d.ts:6:19]
 5 | declare module "foo" {
 6 |   export const bar: 1;
   :                   ^
 7 | }
   `----

  x getNode-plugin(getNode): type: TSTypeAnnotation
   ,-[files/ambient.d.ts:6:20]
 5 | declare module "foo" {
 6 |   export const bar: 1;
   :                    ^
 7 | }
   `----

  x getNode-plugin(getNode): type: Literal
   ,-[files/ambient.d.ts:6:21]
 5 | declare module "foo" {
 6 |   export const bar: 1;
   :                     ^
 7 | }
   `----

  x getNode-plugin(getNode): type: VariableDeclaration
   ,-[files/ambient.d.ts:6:22]
 5 | declare module "foo" {
 6 |   export const bar: 1;
   :                      ^
 7 | }
   `----

  x getNode-plugin(getNode): type: TSModuleBlock
   ,-[files/ambient.d.ts:6:23]
 5 | declare module "foo" {
 6 |   export const bar: 1;
   :                       ^
 7 | }
   `----

  x getNode-plugin(getNode): type: TSModuleBlock
   ,-[files/ambient.d.ts:7:1]
 6 |   export const bar: 1;
 7 | }
   : ^
 8 | 
   `----

  x getNode-plugin(getNode): type: Program
   ,-[files/ambient.d.ts:7:2]
 6 |   export const bar: 1;
 7 | }
   :  ^
 8 | 
   `----

  x getNode-plugin(getNode): type: Program
   ,-[files/ambient.d.ts:8:1]
 7 | }
 8 | 
   : ^
 9 | declare namespace ns {
   `----

  x getNode-plugin(getNode): type: TSModuleDeclaration
    ,-[files/ambient.d.ts:9:1]
  8 | 
  9 | declare namespace ns {
    : ^
 10 |   export const baz: 1;
    `----

  x getNode-plugin(getNode): type: TSModuleDeclaration
    ,-[files/ambient.d.ts:9:7]
  8 | 
  9 | declare namespace ns {
    :       ^
 10 |   export const baz: 1;
    `----

  x getNode-plugin(getNode): type: TSModuleDeclaration
    ,-[files/ambient.d.ts:9:8]
  8 | 
  9 | declare namespace ns {
    :        ^
 10 |   export const baz: 1;
    `----

  x getNode-plugin(getNode): type: TSModuleDeclaration
    ,-[files/ambient.d.ts:9:9]
  8 | 
  9 | declare namespace ns {
    :         ^
 10 |   export const baz: 1;
    `----

  x getNode-plugin(getNode): type: TSModuleDeclaration
    ,-[files/ambient.d.ts:9:17]
  8 | 
  9 | declare namespace ns {
    :                 ^
 10 |   export const baz: 1;
    `----

  x getNode-plugin(getNode): type: TSModuleDeclaration
    ,-[files/ambient.d.ts:9:18]
  8 | 
  9 | declare namespace ns {
    :                  ^
 10 |   export const baz: 1;
    `----

  x getNode-plugin(getNode): type: Identifier
    ,-[files/ambient.d.ts:9:19]
  8 | 
  9 | declare namespace ns {
    :                   ^
 10 |   export const baz: 1;
    `----

  x getNode-plugin(getNode): type: Identifier
    ,-[files/ambient.d.ts:9:20]
  8 | 
  9 | declare namespace ns {
    :                    ^
 10 |   export const baz: 1;
    `----

  x getNode-plugin(getNode): type: TSModuleDeclaration
    ,-[files/ambient.d.ts:9:21]
  8 | 
  9 | declare namespace ns {
    :                     ^
 10 |   export const baz: 1;
    `----

  x getNode-plugin(getNode): type: TSModuleBlock
    ,-[files/ambient.d.ts:9:22]
  8 | 
  9 | declare namespace ns {
    :                      ^
 10 |   export const baz: 1;
    `----

  x getNode-plugin(getNode): type: TSModuleBlock
    ,-[files/ambient.d.ts:9:23]
  8 | 
  9 | declare namespace ns {
    :                       ^
 10 |   export const baz: 1;
    `----

  x getNode-plugin(getNode): type: TSModuleBlock
    ,-[files/ambient.d.ts:10:2]
  9 | declare namespace ns {
 10 |   export const baz: 1;
    :  ^
 11 | }
    `----

  x getNode-plugin(getNode): type: ExportNamedDeclaration
    ,-[files/ambient.d.ts:10:3]
  9 | declare namespace ns {
 10 |   export const baz: 1;
    :   ^
 11 | }
    `----

  x getNode-plugin(getNode): type: ExportNamedDeclaration
    ,-[files/ambient.d.ts:10:8]
  9 | declare namespace ns {
 10 |   export const baz: 1;
    :        ^
 11 | }
    `----

  x getNode-plugin(getNode): type: ExportNamedDeclaration
    ,-[files/ambient.d.ts:10:9]
  9 | declare namespace ns {
 10 |   export const baz: 1;
    :         ^
 11 | }
    `----

  x getNode-plugin(getNode): type: VariableDeclaration
    ,-[files/ambient.d.ts:10:10]
  9 | declare namespace ns {
 10 |   export const baz: 1;
    :          ^
 11 | }
    `----

  x getNode-plugin(getNode): type: VariableDeclaration
    ,-[files/ambient.d.ts:10:14]
  9 | declare namespace ns {
 10 |   export const baz: 1;
    :              ^
 11 | }
    `----

  x getNode-plugin(getNode): type: VariableDeclaration
    ,-[files/ambient.d.ts:10:15]
  9 | declare namespace ns {
 10 |   export const baz: 1;
    :               ^
 11 | }
    `----

  x getNode-plugin(getNode): type: Identifier
    ,-[files/ambient.d.ts:10:16]
  9 | declare namespace ns {
 10 |   export const baz: 1;
    :                ^
 11 | }
    `----

  x getNode-plugin(getNode): type: Identifier
    ,-[files/ambient.d.ts:10:18]
  9 | declare namespace ns {
 10 |   export const baz: 1;
    :                  ^
 11 | }
    `----

  x getNode-plugin(getNode): type: TSTypeAnnotation
    ,-[files/ambient.d.ts:10:19]
  9 | declare namespace ns {
 10 |   export const baz: 1;
    :                   ^
 11 | }
    `----

  x getNode-plugin(getNode): type: TSTypeAnnotation
    ,-[files/ambient.d.ts:10:20]
  9 | declare namespace ns {
 10 |   export const baz: 1;
    :                    ^
 11 | }
    `----

  x getNode-plugin(getNode): type: Literal
    ,-[files/ambient.d.ts:10:21]
  9 | declare namespace ns {
 10 |   export const baz: 1;
    :                     ^
 11 | }
    `----

  x getNode-plugin(getNode): type: VariableDeclaration
    ,-[files/ambient.d.ts:10:22]
  9 | declare namespace ns {
 10 |   export const baz: 1;
    :                      ^
 11 | }
    `----

  x getNode-plugin(getNode): type: TSModuleBlock
    ,-[files/ambient.d.ts:10:23]
  9 | declare namespace ns {
 10 |   export const baz: 1;
    :                       ^
 11 | }
    `----

  x getNode-plugin(getNode): type: TSModuleBlock
    ,-[files/ambient.d.ts:11:1]
 10 |   export const baz: 1;
 11 | }
    : ^
 12 | 
    `----

  x getNode-plugin(getNode): type: Program
    ,-[files/ambient.d.ts:11:2]
 10 |   export const baz: 1;
 11 | }
    :  ^
 12 | 
    `----

  x getNode-plugin(getNode): type: Program
    ,-[files/ambient.d.ts:12:1]
 11 | }
 12 | 
    : ^
 13 | declare module "*.css";
    `----

  x getNode-plugin(getNode): type: TSModuleDeclaration
    ,-[files/ambient.d.ts:13:1]
 12 | 
 13 | declare module "*.css";
    : ^
 14 | 
    `----

  x getNode-plugin(getNode): type: TSModuleDeclaration
    ,-[files/ambient.d.ts:13:7]
 12 | 
 13 | declare module "*.css";
    :       ^
 14 | 
    `----

  x getNode-plugin(getNode): type: TSModuleDeclaration
    ,-[files/ambient.d.ts:13:8]
 12 | 
 13 | declare module "*.css";
    :        ^
 14 | 
    `----

  x getNode-plugin(getNode): type: TSModuleDeclaration
    ,-[files/ambient.d.ts:13:9]
 12 | 
 13 | declare module "*.css";
    :         ^
 14 | 
    `----

  x getNode-plugin(getNode): type: TSModuleDeclaration
    ,-[files/ambient.d.ts:13:14]
 12 | 
 13 | declare module "*.css";
    :              ^
 14 | 
    `----

  x getNode-plugin(getNode): type: TSModuleDeclaration
    ,-[files/ambient.d.ts:13:15]
 12 | 
 13 | declare module "*.css";
    :               ^
 14 | 
    `----

  x getNode-plugin(getNode): type: Literal
    ,-[files/ambient.d.ts:13:16]
 12 | 
 13 | declare module "*.css";
    :                ^
 14 | 
    `----

  x getNode-plugin(getNode): type: Literal
    ,-[files/ambient.d.ts:13:22]
 12 | 
 13 | declare module "*.css";
    :                      ^
 14 | 
    `----

  x getNode-plugin(getNode): type: TSModuleDeclaration
    ,-[files/ambient.d.ts:13:23]
 12 | 
 13 | declare module "*.css";
    :                       ^
 14 | 
    `----

  x getNode-plugin(getNode): type: Program
    ,-[files/ambient.d.ts:13:24]
 12 | 
 13 | declare module "*.css";
    :                        ^
 14 | 
    `----

  x getNode-plugin(getNode): type: Program
    ,-[files/ambient.d.ts:14:1]
 13 | declare module "*.css";
 14 | 
    : ^
 15 | declare module "*.json" with { type: "json" } {}
    `----

  x getNode-plugin(getNode): type: TSModuleDeclaration
    ,-[files/ambient.d.ts:15:1]
 14 | 
 15 | declare module "*.json" with { type: "json" } {}
    : ^
    `----

  x getNode-plugin(getNode): type: TSModuleDeclaration
    ,-[files/ambient.d.ts:15:7]
 14 | 
 15 | declare module "*.json" with { type: "json" } {}
    :       ^
    `----

  x getNode-plugin(getNode): type: TSModuleDeclaration
    ,-[files/ambient.d.ts:15:8]
 14 | 
 15 | declare module "*.json" with { type: "json" } {}
    :        ^
    `----

  x getNode-plugin(getNode): type: TSModuleDeclaration
    ,-[files/ambient.d.ts:15:9]
 14 | 
 15 | declare module "*.json" with { type: "json" } {}
    :         ^
    `----

  x getNode-plugin(getNode): type: TSModuleDeclaration
    ,-[files/ambient.d.ts:15:14]
 14 | 
 15 | declare module "*.json" with { type: "json" } {}
    :              ^
    `----

  x getNode-plugin(getNode): type: TSModuleDeclaration
    ,-[files/ambient.d.ts:15:15]
 14 | 
 15 | declare module "*.json" with { type: "json" } {}
    :               ^
    `----

  x getNode-plugin(getNode): type: Literal
    ,-[files/ambient.d.ts:15:16]
 14 | 
 15 | declare module "*.json" with { type: "json" } {}
    :                ^
    `----

  x getNode-plugin(getNode): type: Literal
    ,-[files/ambient.d.ts:15:23]
 14 | 
 15 | declare module "*.json" with { type: "json" } {}
    :                       ^
    `----

  x getNode-plugin(getNode): type: TSModuleDeclaration
    ,-[files/ambient.d.ts:15:24]
 14 | 
 15 | declare module "*.json" with { type: "json" } {}
    :                        ^
    `----

  x getNode-plugin(getNode): type: TSModuleDeclaration
    ,-[files/ambient.d.ts:15:25]
 14 | 
 15 | declare module "*.json" with { type: "json" } {}
    :                         ^
    `----

  x getNode-plugin(getNode): type: TSModuleDeclaration
    ,-[files/ambient.d.ts:15:28]
 14 | 
 15 | declare module "*.json" with { type: "json" } {}
    :                            ^
    `----

  x getNode-plugin(getNode): type: TSModuleDeclaration
    ,-[files/ambient.d.ts:15:29]
 14 | 
 15 | declare module "*.json" with { type: "json" } {}
    :                             ^
    `----

  x getNode-plugin(getNode): type: TSModuleDeclaration
    ,-[files/ambient.d.ts:15:30]
 14 | 
 15 | declare module "*.json" with { type: "json" } {}
    :                              ^
    `----

  x getNode-plugin(getNode): type: TSModuleDeclaration
    ,-[files/ambient.d.ts:15:31]
 14 | 
 15 | declare module "*.json" with { type: "json" } {}
    :                               ^
    `----

  x getNode-plugin(getNode): type: Identifier
    ,-[files/ambient.d.ts:15:32]
 14 | 
 15 | declare module "*.json" with { type: "json" } {}
    :                                ^
    `----

  x getNode-plugin(getNode): type: Identifier
    ,-[files/ambient.d.ts:15:35]
 14 | 
 15 | declare module "*.json" with { type: "json" } {}
    :                                   ^
    `----

  x getNode-plugin(getNode): type: ImportAttribute
    ,-[files/ambient.d.ts:15:36]
 14 | 
 15 | declare module "*.json" with { type: "json" } {}
    :                                    ^
    `----

  x getNode-plugin(getNode): type: ImportAttribute
    ,-[files/ambient.d.ts:15:37]
 14 | 
 15 | declare module "*.json" with { type: "json" } {}
    :                                     ^
    `----

  x getNode-plugin(getNode): type: Literal
    ,-[files/ambient.d.ts:15:38]
 14 | 
 15 | declare module "*.json" with { type: "json" } {}
    :                                      ^
    `----

  x getNode-plugin(getNode): type: Literal
    ,-[files/ambient.d.ts:15:43]
 14 | 
 15 | declare module "*.json" with { type: "json" } {}
    :                                           ^
    `----

  x getNode-plugin(getNode): type: TSModuleDeclaration
    ,-[files/ambient.d.ts:15:44]
 14 | 
 15 | declare module "*.json" with { type: "json" } {}
    :                                            ^
    `----

  x getNode-plugin(getNode): type: TSModuleDeclaration
    ,-[files/ambient.d.ts:15:45]
 14 | 
 15 | declare module "*.json" with { type: "json" } {}
    :                                             ^
    `----

  x getNode-plugin(getNode): type: TSModuleDeclaration
    ,-[files/ambient.d.ts:15:46]
 14 | 
 15 | declare module "*.json" with { type: "json" } {}
    :                                              ^
    `----

  x getNode-plugin(getNode): type: TSModuleBlock
    ,-[files/ambient.d.ts:15:47]
 14 | 
 15 | declare module "*.json" with { type: "json" } {}
    :                                               ^
    `----

  x getNode-plugin(getNode): type: TSModuleBlock
    ,-[files/ambient.d.ts:15:48]
 14 | 
 15 | declare module "*.json" with { type: "json" } {}
    :                                                ^
    `----

  x getNode-plugin(getNode): type: Program
    ,-[files/ambient.d.ts:15:49]
 14 | 
 15 | declare module "*.json" with { type: "json" } {}
    :                                                 ^
    `----

  x getNode-plugin(getNode): type: null
    ,-[files/ambient.d.ts:16:1]
 15 | declare module "*.json" with { type: "json" } {}
    `----

  x getNode-plugin(getNode): type: null
    ,-[files/ambient.d.ts:16:1]
 15 | declare module "*.json" with { type: "json" } {}
    `----

  x getNode-plugin(getNode): type: Program
   ,-[files/index.ts:1:1]
 1 | // Comment
   : ^
 2 | 
   `----

  x getNode-plugin(getNode): type: Program
   ,-[files/index.ts:2:1]
 1 | // Comment
 2 | 
   : ^
 3 | let foo = 1 + 2;
   `----

  x getNode-plugin(getNode): type: VariableDeclaration
   ,-[files/index.ts:3:1]
 2 | 
 3 | let foo = 1 + 2;
   : ^
 4 | 
   `----

  x getNode-plugin(getNode): type: VariableDeclaration
   ,-[files/index.ts:3:3]
 2 | 
 3 | let foo = 1 + 2;
   :   ^
 4 | 
   `----

  x getNode-plugin(getNode): type: VariableDeclaration
   ,-[files/index.ts:3:4]
 2 | 
 3 | let foo = 1 + 2;
   :    ^
 4 | 
   `----

  x getNode-plugin(getNode): type: Identifier
   ,-[files/index.ts:3:5]
 2 | 
 3 | let foo = 1 + 2;
   :     ^
 4 | 
   `----

  x getNode-plugin(getNode): type: Identifier
   ,-[files/index.ts:3:7]
 2 | 
 3 | let foo = 1 + 2;
   :       ^
 4 | 
   `----

  x getNode-plugin(getNode): type: VariableDeclarator
   ,-[files/index.ts:3:8]
 2 | 
 3 | let foo = 1 + 2;
   :        ^
 4 | 
   `----

  x getNode-plugin(getNode): type: VariableDeclarator
   ,-[files/index.ts:3:9]
 2 | 
 3 | let foo = 1 + 2;
   :         ^
 4 | 
   `----

  x getNode-plugin(getNode): type: VariableDeclarator
   ,-[files/index.ts:3:10]
 2 | 
 3 | let foo = 1 + 2;
   :          ^
 4 | 
   `----

  x getNode-plugin(getNode): type: Literal
   ,-[files/index.ts:3:11]
 2 | 
 3 | let foo = 1 + 2;
   :           ^
 4 | 
   `----

  x getNode-plugin(getNode): type: BinaryExpression
   ,-[files/index.ts:3:12]
 2 | 
 3 | let foo = 1 + 2;
   :            ^
 4 | 
   `----

  x getNode-plugin(getNode): type: BinaryExpression
   ,-[files/index.ts:3:13]
 2 | 
 3 | let foo = 1 + 2;
   :             ^
 4 | 
   `----

  x getNode-plugin(getNode): type: BinaryExpression
   ,-[files/index.ts:3:14]
 2 | 
 3 | let foo = 1 + 2;
   :              ^
 4 | 
   `----

  x getNode-plugin(getNode): type: Literal
   ,-[files/index.ts:3:15]
 2 | 
 3 | let foo = 1 + 2;
   :               ^
 4 | 
   `----

  x getNode-plugin(getNode): type: VariableDeclaration
   ,-[files/index.ts:3:16]
 2 | 
 3 | let foo = 1 + 2;
   :                ^
 4 | 
   `----

  x getNode-plugin(getNode): type: Program
   ,-[files/index.ts:3:17]
 2 | 
 3 | let foo = 1 + 2;
   :                 ^
 4 | 
   `----

  x getNode-plugin(getNode): type: Program
   ,-[files/index.ts:4:1]
 3 | let foo = 1 + 2;
 4 | 
   : ^
 5 | `___${123}___`;
   `----

  x getNode-plugin(getNode): type: TemplateElement
   ,-[files/index.ts:5:1]
 4 | 
 5 | `___${123}___`;
   : ^
 6 | 
   `----

  x getNode-plugin(getNode): type: TemplateElement
   ,-[files/index.ts:5:6]
 4 | 
 5 | `___${123}___`;
   :      ^
 6 | 
   `----

  x getNode-plugin(getNode): type: Literal
   ,-[files/index.ts:5:7]
 4 | 
 5 | `___${123}___`;
   :       ^
 6 | 
   `----

  x getNode-plugin(getNode): type: Literal
   ,-[files/index.ts:5:9]
 4 | 
 5 | `___${123}___`;
   :         ^
 6 | 
   `----

  x getNode-plugin(getNode): type: TemplateElement
   ,-[files/index.ts:5:10]
 4 | 
 5 | `___${123}___`;
   :          ^
 6 | 
   `----

  x getNode-plugin(getNode): type: TemplateElement
   ,-[files/index.ts:5:14]
 4 | 
 5 | `___${123}___`;
   :              ^
 6 | 
   `----

  x getNode-plugin(getNode): type: ExpressionStatement
   ,-[files/index.ts:5:15]
 4 | 
 5 | `___${123}___`;
   :               ^
 6 | 
   `----

  x getNode-plugin(getNode): type: Program
   ,-[files/index.ts:5:16]
 4 | 
 5 | `___${123}___`;
   :                ^
 6 | 
   `----

  x getNode-plugin(getNode): type: Program
   ,-[files/index.ts:6:1]
 5 | `___${123}___`;
 6 | 
   : ^
 7 | type T = `___${123}___`;
   `----

  x getNode-plugin(getNode): type: TSTypeAliasDeclaration
   ,-[files/index.ts:7:1]
 6 | 
 7 | type T = `___${123}___`;
   : ^
 8 | 
   `----

  x getNode-plugin(getNode): type: TSTypeAliasDeclaration
   ,-[files/index.ts:7:4]
 6 | 
 7 | type T = `___${123}___`;
   :    ^
 8 | 
   `----

  x getNode-plugin(getNode): type: TSTypeAliasDeclaration
   ,-[files/index.ts:7:5]
 6 | 
 7 | type T = `___${123}___`;
   :     ^
 8 | 
   `----

  x getNode-plugin(getNode): type: Identifier
   ,-[files/index.ts:7:6]
 6 | 
 7 | type T = `___${123}___`;
   :      ^
 8 | 
   `----

  x getNode-plugin(getNode): type: TSTypeAliasDeclaration
   ,-[files/index.ts:7:7]
 6 | 
 7 | type T = `___${123}___`;
   :       ^
 8 | 
   `----

  x getNode-plugin(getNode): type: TSTypeAliasDeclaration
   ,-[files/index.ts:7:8]
 6 | 
 7 | type T = `___${123}___`;
   :        ^
 8 | 
   `----

  x getNode-plugin(getNode): type: TSTypeAliasDeclaration
   ,-[files/index.ts:7:9]
 6 | 
 7 | type T = `___${123}___`;
   :         ^
 8 | 
   `----

  x getNode-plugin(getNode): type: TemplateElement
   ,-[files/index.ts:7:10]
 6 | 
 7 | type T = `___${123}___`;
   :          ^
 8 | 
   `----

  x getNode-plugin(getNode): type: TemplateElement
   ,-[files/index.ts:7:15]
 6 | 
 7 | type T = `___${123}___`;
   :               ^
 8 | 
   `----

  x getNode-plugin(getNode): type: Literal
   ,-[files/index.ts:7:16]
 6 | 
 7 | type T = `___${123}___`;
   :                ^
 8 | 
   `----

  x getNode-plugin(getNode): type: Literal
   ,-[files/index.ts:7:18]
 6 | 
 7 | type T = `___${123}___`;
   :                  ^
 8 | 
   `----

  x getNode-plugin(getNode): type: TemplateElement
   ,-[files/index.ts:7:19]
 6 | 
 7 | type T = `___${123}___`;
   :                   ^
 8 | 
   `----

  x getNode-plugin(getNode): type: TemplateElement
   ,-[files/index.ts:7:23]
 6 | 
 7 | type T = `___${123}___`;
   :                       ^
 8 | 
   `----

  x getNode-plugin(getNode): type: TSTypeAliasDeclaration
   ,-[files/index.ts:7:24]
 6 | 
 7 | type T = `___${123}___`;
   :                        ^
 8 | 
   `----

  x getNode-plugin(getNode): type: Program
   ,-[files/index.ts:7:25]
 6 | 
 7 | type T = `___${123}___`;
   :                         ^
 8 | 
   `----

  x getNode-plugin(getNode): type: Program
   ,-[files/index.ts:9:11]
 8 | 
 9 | // Comment
   :           ^
   `----

  x getNode-plugin(getNode): type: null
   ,-[files/index.ts:10:1]
 9 | // Comment
   `----

  x getNode-plugin(getNode): type: null
   ,-[files/index.ts:10:1]
 9 | // Comment
   `----

Found 0 warnings and 142 errors.
Finished in Xms on 2 files with 1 rules using X threads.
```

# stderr
```
```
