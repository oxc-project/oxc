// DIVERGENCES.md#comment-free-layout-kept
export /* c */ @dec class A {}
export @dec class B {}
call = call(/* call argument long long long long long long long long long long long long long */);
type C<
  R extends B | C = // c
  D
> = R;
