// DIVERGENCES.md#jsx-spread-suppression
x = <div {...(/* prettier-ignore */ a   +b).c} />;
x = <div {.../* prettier-ignore */ a   +b} />;
x = <div {/* prettier-ignore */ ...a   +b} />;
x = <div {/* c */ .../* d */ a   +b} />;
x = <div {...(
  // prettier-ignore
  a   +b).c} />;
x = <div>{...(/* prettier-ignore */ a   +b).c}</div>;
x = <div {...(/* prettier-ignore */ a).p} />;
