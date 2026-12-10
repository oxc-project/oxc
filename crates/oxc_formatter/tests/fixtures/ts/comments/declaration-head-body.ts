// Comments between a declaration's head and its body `{` stay outside the
// braces (head-body comment policy): a block comment inline, a line comment
// keeping its position with the `{` forced onto the next line, an own-line
// comment keeping its own line.
// Known divergence (DIVERGENCES.md#head-body-comment-relocation;
// typescript/interface{,2}/comments*.ts): Prettier pulls
// line and own-line comments inside the braces (`{\n  // c`), or past them
// entirely for enum/namespace (`enum E {} // c`) -- attachment artifacts of
// the kind prettier is currently fixing elsewhere (prettier#19894 family,
// open prettier#5900).
enum E1 /* c */ {}
enum E2 // c
{}
enum E3
// c
{}

interface I1 /* c */ {}
interface I2 // c
{}
interface I3
// c
{}
interface I4 extends Base /* c */ {}
interface I5 extends Base // c
{}

namespace N1 /* c */ {}
namespace N2 // c
{}
namespace N3
// c
{}
namespace A.B /* c */ {}

declare module "m1" /* c */ {}
declare module "m2" // c
{}

declare module "*.a" /* name */ with /* with */ { type: "css" } /* attributes */ {}
declare module "*.b" // name
with { type: "css" } {}
declare module "*.c" with // with
{ type: "css" } {}
declare module "*.d" with { type: "css" } // attributes
{}
declare module "*.e" // name
with { type: "css" };
declare module "*.f" with // with
{ type: "css" };
declare module "*.g" with

// with
{ type: "css" } {}

declare global /* c */ {}
