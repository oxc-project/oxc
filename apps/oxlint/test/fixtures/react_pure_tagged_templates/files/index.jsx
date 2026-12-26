import { useCallback, useMemo } from "react";
import { gql as myGql } from "graphql-tag";

export function ConfiguredTags({ items, color }) {
  const baseStyle = tag`base`;
  const data = useMemo(
    () =>
      createGroup({
        baseStyle,
        label: i18n.t`greeting`,
        raw: String.raw`path`,
        sql: JSON.sql`SELECT 1`,
        box: ui.div`${color}`,
        query: myGql`query { id }`,
        items,
      }),
    [baseStyle, items, color],
  );
  return <div data={data} />;
}

export function UnconfiguredTag({ items }) {
  const data = useMemo(() => createGroup({ items, title: other`heading` }), [items]);
  return <div data={data} />;
}

export function MissingInterpolationDep({ color }) {
  const data = useMemo(() => createGroup({ box: ui.div`${color}` }), []);
  return <div data={data} />;
}

export function useBrokenMemoization(props) {
  const values = [];
  useHook();
  values.push(props);
  return useCallback(() => [tag`red`, values], [values]);
}

export function WildcardDoesNotShadowHook({ cond }) {
  if (cond) {
    ui.useTheme();
  }
  return <div />;
}
