// @validateStaticComponents @outputMode:"lint"
import { useMemo } from 'react';
import { Stable } from './stable';

export function Component() {
  const C = useMemo(() => {
    let cached;
    const read = () => (cached = 1);
    read();
    return Stable;
  }, []);
  return <C />;
}
