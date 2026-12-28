// https://github.com/oxc-project/oxc/issues/26240
async function connectionAccess(row: BingConnectionRow): Promise<{ row: BingConnectionRow; bundle: BingCredentialBundle; accessToken: string }> {}
function isFoo(x: unknown): x is { identifier: string; kind: Kind; block: string; version: number } {}
function f(x: X): (a: A) => { identifier: string; kind: Kind; block: string; authorizationVersion: number } {}
function f(x: X): new () => { identifier: string; kind: Kind; block: string; authorizationVersion: number } {}
foo(options, function (state): ReadonlyArray<{ identifier: string; kind: Kind; block: string }> {});
foo(function (state: State): ReadonlyArray<{ identifier: string; kind: Kind; block: string }> {});
class A {
  load(state: State): ReadonlyArray<{ readonly identifier: string; readonly kind: Kind; readonly block: string }> {}
}
interface I {
  load(state: State): ReadonlyArray<{ readonly identifier: string; readonly kind: Kind; readonly block: string }>;
  new (state: State): ReadonlyArray<{ readonly identifier: string; readonly kind: Kind; readonly block: string }>;
}
type F = (state: State) => ReadonlyArray<{ readonly identifier: string; readonly kind: Kind; readonly block: string }>;

// No object breaks with the parameters broken
function load(state: State1234567890): ReadonlyArray<{ readonly identifier: string }> {}
function f(xxxxxxxxxxxxxxxxxx: X): Pair<FirstVeryLongNameFirstVeryLongNameFirstVeryLongName, { a: number; b: string }> {}

// The parameters are broken in the source
export async function whoAmI(params: {
    accessToken: string } & CredentialsParams): Promise<WhoAmI & { auth: AuthInfo }> {}

// Broken in the source
function short(x: X): Promise<{
  a: string }> {}
async function connectionAccess(row: BingConnectionRow): Promise<{
  row: BingConnectionRow; bundle: BingCredentialBundle; accessToken: string }> {}
client.get().send<{ veryLongPropertyName: SomeLongType; otherPropertyName: SomeOtherLongType }>();
foo(opts, function (x): /* c */ A | {
  b: string } {});
