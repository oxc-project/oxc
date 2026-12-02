# Exit code
1

# stdout
```
  x optional-undefined(check): CallExpression.typeArguments is undefined
   ,-[files/missing.ts:6:1]
 5 | 
 6 | foo();
   : ^^^^^
 7 | new Bar();
   `----

  x optional-undefined(check): ExpressionStatement.directive is undefined
   ,-[files/missing.ts:6:1]
 5 | 
 6 | foo();
   : ^^^^^^
 7 | new Bar();
   `----

  x optional-undefined(check): NewExpression.typeArguments is undefined
   ,-[files/missing.ts:7:1]
 6 | foo();
 7 | new Bar();
   : ^^^^^^^^^
 8 | tag`x`;
   `----

  x optional-undefined(check): ExpressionStatement.directive is undefined
   ,-[files/missing.ts:7:1]
 6 | foo();
 7 | new Bar();
   : ^^^^^^^^^^
 8 | tag`x`;
   `----

  x optional-undefined(check): TaggedTemplateExpression.typeArguments is undefined
   ,-[files/missing.ts:8:1]
 7 | new Bar();
 8 | tag`x`;
   : ^^^^^^
 9 | 
   `----

  x optional-undefined(check): ExpressionStatement.directive is undefined
   ,-[files/missing.ts:8:1]
 7 | new Bar();
 8 | tag`x`;
   : ^^^^^^^
 9 | 
   `----

  x optional-undefined(check): FunctionDeclaration.returnType is undefined
    ,-[files/missing.ts:10:1]
  9 | 
 10 | function fn() {}
    : ^^^^^^^^^^^^^^^^
 11 | 
    `----

  x optional-undefined(check): FunctionDeclaration.typeParameters is undefined
    ,-[files/missing.ts:10:1]
  9 | 
 10 | function fn() {}
    : ^^^^^^^^^^^^^^^^
 11 | 
    `----

  x optional-undefined(check): ArrowFunctionExpression.returnType is undefined
    ,-[files/missing.ts:12:15]
 11 | 
 12 | const arrow = () => {};
    :               ^^^^^^^^
 13 | 
    `----

  x optional-undefined(check): ArrowFunctionExpression.typeParameters is undefined
    ,-[files/missing.ts:12:15]
 11 | 
 12 | const arrow = () => {};
    :               ^^^^^^^^
 13 | 
    `----

  x optional-undefined(check): ExpressionStatement.directive is undefined
    ,-[files/missing.ts:14:1]
 13 | 
 14 | ("string literal statement");
    : ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
 15 | 
    `----

  x optional-undefined(check): ClassDeclaration.superTypeArguments is undefined
    ,-[files/missing.ts:16:1]
 15 | 
 16 | class Klass {}
    : ^^^^^^^^^^^^^^
 17 | 
    `----

  x optional-undefined(check): ClassDeclaration.typeParameters is undefined
    ,-[files/missing.ts:16:1]
 15 | 
 16 | class Klass {}
    : ^^^^^^^^^^^^^^
 17 | 
    `----

  x optional-undefined(check): TSEnumMember.initializer is undefined
    ,-[files/missing.ts:19:3]
 18 | enum Enum {
 19 |   Member,
    :   ^^^^^^
 20 | }
    `----

  x optional-undefined(check): TSTypeAliasDeclaration.typeParameters is undefined
    ,-[files/missing.ts:22:1]
 21 | 
 22 | type Alias = string;
    : ^^^^^^^^^^^^^^^^^^^^
 23 | 
    `----

  x optional-undefined(check): TSTypeAliasDeclaration.typeParameters is [object Object]
    ,-[files/missing.ts:24:1]
 23 | 
 24 | type Param<T> = T;
    : ^^^^^^^^^^^^^^^^^^
 25 | 
    `----

  x optional-undefined(check): TSTypeParameter.constraint is undefined
    ,-[files/missing.ts:24:12]
 23 | 
 24 | type Param<T> = T;
    :            ^
 25 | 
    `----

  x optional-undefined(check): TSTypeParameter.default is undefined
    ,-[files/missing.ts:24:12]
 23 | 
 24 | type Param<T> = T;
    :            ^
 25 | 
    `----

  x optional-undefined(check): TSMethodSignature.accessibility is undefined
    ,-[files/missing.ts:27:3]
 26 | interface Interface {
 27 |   method(): void;
    :   ^^^^^^^^^^^^^^^
 28 |   [k: string]: any;
    `----

  x optional-undefined(check): TSMethodSignature.typeParameters is undefined
    ,-[files/missing.ts:27:3]
 26 | interface Interface {
 27 |   method(): void;
    :   ^^^^^^^^^^^^^^^
 28 |   [k: string]: any;
    `----

  x optional-undefined(check): TSIndexSignature.accessibility is undefined
    ,-[files/missing.ts:28:3]
 27 |   method(): void;
 28 |   [k: string]: any;
    :   ^^^^^^^^^^^^^^^^^
 29 | }
    `----

  x optional-undefined(check): FunctionDeclaration.returnType is undefined
    ,-[files/missing.ts:31:1]
 30 | 
 31 | function rest(...args) {}
    : ^^^^^^^^^^^^^^^^^^^^^^^^^
 32 | 
    `----

  x optional-undefined(check): FunctionDeclaration.typeParameters is undefined
    ,-[files/missing.ts:31:1]
 30 | 
 31 | function rest(...args) {}
    : ^^^^^^^^^^^^^^^^^^^^^^^^^
 32 | 
    `----

  x optional-undefined(check): RestElement.typeAnnotation is undefined
    ,-[files/missing.ts:31:15]
 30 | 
 31 | function rest(...args) {}
    :               ^^^^^^^
 32 | 
    `----

  x optional-undefined(check): RestElement.value is undefined
    ,-[files/missing.ts:31:15]
 30 | 
 31 | function rest(...args) {}
    :               ^^^^^^^
 32 | 
    `----

  x optional-undefined(check): Identifier.typeAnnotation is undefined
    ,-[files/missing.ts:33:5]
 32 | 
 33 | let typedIdentifier;
    :     ^^^^^^^^^^^^^^^
 34 | 
    `----

  x optional-undefined(check): ObjectPattern.typeAnnotation is undefined
    ,-[files/missing.ts:35:7]
 34 | 
 35 | const { x, ...restPattern } = obj;
    :       ^^^^^^^^^^^^^^^^^^^^^
 36 | 
    `----

  x optional-undefined(check): RestElement.typeAnnotation is undefined
    ,-[files/missing.ts:35:12]
 34 | 
 35 | const { x, ...restPattern } = obj;
    :            ^^^^^^^^^^^^^^
 36 | 
    `----

  x optional-undefined(check): RestElement.value is undefined
    ,-[files/missing.ts:35:12]
 34 | 
 35 | const { x, ...restPattern } = obj;
    :            ^^^^^^^^^^^^^^
 36 | 
    `----

  x optional-undefined(check): ForStatement.init is null
    ,-[files/missing.ts:37:1]
 36 | 
 37 | for (;;) {}
    : ^^^^^^^^^^^
 38 | try {
    `----

  x optional-undefined(check): ForStatement.test is null
    ,-[files/missing.ts:37:1]
 36 | 
 37 | for (;;) {}
    : ^^^^^^^^^^^
 38 | try {
    `----

  x optional-undefined(check): ForStatement.update is null
    ,-[files/missing.ts:37:1]
 36 | 
 37 | for (;;) {}
    : ^^^^^^^^^^^
 38 | try {
    `----

  x optional-undefined(check): CatchClause.param is null
    ,-[files/missing.ts:39:3]
 38 | try {
 39 | } catch {}
    :   ^^^^^^^^
 40 | const fnExpr = function () {};
    `----

  x optional-undefined(check): FunctionExpression.id is null
    ,-[files/missing.ts:40:16]
 39 | } catch {}
 40 | const fnExpr = function () {};
    :                ^^^^^^^^^^^^^^
    `----

  x optional-undefined(check): ExpressionStatement.directive is use strict
   ,-[files/present.ts:1:1]
 1 | "use strict";
   : ^^^^^^^^^^^^^
 2 | 
   `----

  x optional-undefined(check): CallExpression.typeArguments is [object Object]
   ,-[files/present.ts:6:1]
 5 | 
 6 | foo<string>();
   : ^^^^^^^^^^^^^
 7 | new Bar<number>();
   `----

  x optional-undefined(check): ExpressionStatement.directive is undefined
   ,-[files/present.ts:6:1]
 5 | 
 6 | foo<string>();
   : ^^^^^^^^^^^^^^
 7 | new Bar<number>();
   `----

  x optional-undefined(check): NewExpression.typeArguments is [object Object]
   ,-[files/present.ts:7:1]
 6 | foo<string>();
 7 | new Bar<number>();
   : ^^^^^^^^^^^^^^^^^
 8 | tag<number>`x`;
   `----

  x optional-undefined(check): ExpressionStatement.directive is undefined
   ,-[files/present.ts:7:1]
 6 | foo<string>();
 7 | new Bar<number>();
   : ^^^^^^^^^^^^^^^^^^
 8 | tag<number>`x`;
   `----

  x optional-undefined(check): TaggedTemplateExpression.typeArguments is [object Object]
   ,-[files/present.ts:8:1]
 7 | new Bar<number>();
 8 | tag<number>`x`;
   : ^^^^^^^^^^^^^^
 9 | 
   `----

  x optional-undefined(check): ExpressionStatement.directive is undefined
   ,-[files/present.ts:8:1]
 7 | new Bar<number>();
 8 | tag<number>`x`;
   : ^^^^^^^^^^^^^^^
 9 | 
   `----

  x optional-undefined(check): FunctionDeclaration.returnType is [object Object]
    ,-[files/present.ts:10:1]
  9 | 
 10 | function fn<T>(): T {}
    : ^^^^^^^^^^^^^^^^^^^^^^
 11 | 
    `----

  x optional-undefined(check): FunctionDeclaration.typeParameters is [object Object]
    ,-[files/present.ts:10:1]
  9 | 
 10 | function fn<T>(): T {}
    : ^^^^^^^^^^^^^^^^^^^^^^
 11 | 
    `----

  x optional-undefined(check): TSTypeParameter.constraint is undefined
    ,-[files/present.ts:10:13]
  9 | 
 10 | function fn<T>(): T {}
    :             ^
 11 | 
    `----

  x optional-undefined(check): TSTypeParameter.default is undefined
    ,-[files/present.ts:10:13]
  9 | 
 10 | function fn<T>(): T {}
    :             ^
 11 | 
    `----

  x optional-undefined(check): ArrowFunctionExpression.returnType is [object Object]
    ,-[files/present.ts:12:15]
 11 | 
 12 | const arrow = <T>(x: T): T => x;
    :               ^^^^^^^^^^^^^^^^^
 13 | 
    `----

  x optional-undefined(check): ArrowFunctionExpression.typeParameters is [object Object]
    ,-[files/present.ts:12:15]
 11 | 
 12 | const arrow = <T>(x: T): T => x;
    :               ^^^^^^^^^^^^^^^^^
 13 | 
    `----

  x optional-undefined(check): TSTypeParameter.constraint is undefined
    ,-[files/present.ts:12:16]
 11 | 
 12 | const arrow = <T>(x: T): T => x;
    :                ^
 13 | 
    `----

  x optional-undefined(check): TSTypeParameter.default is undefined
    ,-[files/present.ts:12:16]
 11 | 
 12 | const arrow = <T>(x: T): T => x;
    :                ^
 13 | 
    `----

  x optional-undefined(check): ClassDeclaration.superTypeArguments is [object Object]
    ,-[files/present.ts:14:1]
 13 |     
 14 | ,-> class Klass<T> extends Base<number> {
 15 | |     private method(): void {}
 16 | |     public prop: string = "x";
 17 | `-> }
 18 |     
    `----

  x optional-undefined(check): ClassDeclaration.typeParameters is [object Object]
    ,-[files/present.ts:14:1]
 13 |     
 14 | ,-> class Klass<T> extends Base<number> {
 15 | |     private method(): void {}
 16 | |     public prop: string = "x";
 17 | `-> }
 18 |     
    `----

  x optional-undefined(check): TSTypeParameter.constraint is undefined
    ,-[files/present.ts:14:13]
 13 | 
 14 | class Klass<T> extends Base<number> {
    :             ^
 15 |   private method(): void {}
    `----

  x optional-undefined(check): TSTypeParameter.default is undefined
    ,-[files/present.ts:14:13]
 13 | 
 14 | class Klass<T> extends Base<number> {
    :             ^
 15 |   private method(): void {}
    `----

  x optional-undefined(check): MethodDefinition.accessibility is private
    ,-[files/present.ts:15:3]
 14 | class Klass<T> extends Base<number> {
 15 |   private method(): void {}
    :   ^^^^^^^^^^^^^^^^^^^^^^^^^
 16 |   public prop: string = "x";
    `----

  x optional-undefined(check): FunctionExpression.id is null
    ,-[files/present.ts:15:17]
 14 | class Klass<T> extends Base<number> {
 15 |   private method(): void {}
    :                 ^^^^^^^^^^^
 16 |   public prop: string = "x";
    `----

  x optional-undefined(check): PropertyDefinition.accessibility is public
    ,-[files/present.ts:16:3]
 15 |   private method(): void {}
 16 |   public prop: string = "x";
    :   ^^^^^^^^^^^^^^^^^^^^^^^^^^
 17 | }
    `----

  x optional-undefined(check): PropertyDefinition.typeAnnotation is [object Object]
    ,-[files/present.ts:16:3]
 15 |   private method(): void {}
 16 |   public prop: string = "x";
    :   ^^^^^^^^^^^^^^^^^^^^^^^^^^
 17 | }
    `----

  x optional-undefined(check): TSEnumMember.initializer is [object Object]
    ,-[files/present.ts:20:3]
 19 | enum Enum {
 20 |   Member = 1,
    :   ^^^^^^^^^^
 21 | }
    `----

  x optional-undefined(check): TSTypeAliasDeclaration.typeParameters is [object Object]
    ,-[files/present.ts:23:1]
 22 | 
 23 | type Alias<T> = T;
    : ^^^^^^^^^^^^^^^^^^
 24 | 
    `----

  x optional-undefined(check): TSTypeParameter.constraint is undefined
    ,-[files/present.ts:23:12]
 22 | 
 23 | type Alias<T> = T;
    :            ^
 24 | 
    `----

  x optional-undefined(check): TSTypeParameter.default is undefined
    ,-[files/present.ts:23:12]
 22 | 
 23 | type Alias<T> = T;
    :            ^
 24 | 
    `----

  x optional-undefined(check): TSTypeAliasDeclaration.typeParameters is [object Object]
    ,-[files/present.ts:25:1]
 24 | 
 25 | type Param<T extends string = "a"> = T;
    : ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
 26 | 
    `----

  x optional-undefined(check): TSTypeParameter.constraint is [object Object]
    ,-[files/present.ts:25:12]
 24 | 
 25 | type Param<T extends string = "a"> = T;
    :            ^^^^^^^^^^^^^^^^^^^^^^
 26 | 
    `----

  x optional-undefined(check): TSTypeParameter.default is [object Object]
    ,-[files/present.ts:25:12]
 24 | 
 25 | type Param<T extends string = "a"> = T;
    :            ^^^^^^^^^^^^^^^^^^^^^^
 26 | 
    `----

  x optional-undefined(check): TSMethodSignature.accessibility is undefined
    ,-[files/present.ts:28:3]
 27 | interface Interface {
 28 |   method<T>(): void;
    :   ^^^^^^^^^^^^^^^^^^
 29 | }
    `----

  x optional-undefined(check): TSMethodSignature.typeParameters is [object Object]
    ,-[files/present.ts:28:3]
 27 | interface Interface {
 28 |   method<T>(): void;
    :   ^^^^^^^^^^^^^^^^^^
 29 | }
    `----

  x optional-undefined(check): TSTypeParameter.constraint is undefined
    ,-[files/present.ts:28:10]
 27 | interface Interface {
 28 |   method<T>(): void;
    :          ^
 29 | }
    `----

  x optional-undefined(check): TSTypeParameter.default is undefined
    ,-[files/present.ts:28:10]
 27 | interface Interface {
 28 |   method<T>(): void;
    :          ^
 29 | }
    `----

  x optional-undefined(check): FunctionDeclaration.returnType is undefined
    ,-[files/present.ts:31:1]
 30 | 
 31 | function rest(...args: string[]) {}
    : ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
 32 | 
    `----

  x optional-undefined(check): FunctionDeclaration.typeParameters is undefined
    ,-[files/present.ts:31:1]
 30 | 
 31 | function rest(...args: string[]) {}
    : ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
 32 | 
    `----

  x optional-undefined(check): RestElement.typeAnnotation is [object Object]
    ,-[files/present.ts:31:15]
 30 | 
 31 | function rest(...args: string[]) {}
    :               ^^^^^^^^^^^^^^^^^
 32 | 
    `----

  x optional-undefined(check): RestElement.value is undefined
    ,-[files/present.ts:31:15]
 30 | 
 31 | function rest(...args: string[]) {}
    :               ^^^^^^^^^^^^^^^^^
 32 | 
    `----

  x optional-undefined(check): Identifier.typeAnnotation is [object Object]
    ,-[files/present.ts:33:5]
 32 | 
 33 | let typedIdentifier: string;
    :     ^^^^^^^^^^^^^^^^^^^^^^^
 34 | 
    `----

  x optional-undefined(check): ObjectPattern.typeAnnotation is [object Object]
    ,-[files/present.ts:35:7]
 34 | 
 35 | const { x, ...restPattern }: any = obj;
    :       ^^^^^^^^^^^^^^^^^^^^^^^^^^
    `----

  x optional-undefined(check): RestElement.typeAnnotation is undefined
    ,-[files/present.ts:35:12]
 34 | 
 35 | const { x, ...restPattern }: any = obj;
    :            ^^^^^^^^^^^^^^
    `----

  x optional-undefined(check): RestElement.value is undefined
    ,-[files/present.ts:35:12]
 34 | 
 35 | const { x, ...restPattern }: any = obj;
    :            ^^^^^^^^^^^^^^
    `----

Found 0 warnings and 76 errors.
Finished in Xms on 2 files with 1 rules using X threads.
```

# stderr
```
```
