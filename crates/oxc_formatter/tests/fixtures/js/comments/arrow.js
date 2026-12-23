() =>
  // comment
  [];

() =>
  // comment
  ({});

() /* comment1 */ => /* comment2 */ { };

() /**/ => //
  () /**/ => /**/
    () /**/ => /**/ {
      //
    }

call(
  () /* comment1 */ => /* comment2 */ { }
);

call(
  () /**/ => //
    () /**/ => /**/
      () /**/ => /**/ {
        //
      }
);

// DIVERGENCES.md#adjacent-comment-space
f = (a) /* b *//* c */ => a;
