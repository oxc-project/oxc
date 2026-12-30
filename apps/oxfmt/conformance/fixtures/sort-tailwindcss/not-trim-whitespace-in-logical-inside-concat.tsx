const A = <div className={"btn" + (a && " p-4 flex")} />;
const B = <div className={(a || "p-4 flex ") + "btn"} />;
const C = <div className={"btn" + (a ?? (b && ` p-4 flex`))} />;
