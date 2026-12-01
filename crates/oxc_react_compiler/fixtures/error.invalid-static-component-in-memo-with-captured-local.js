// @validateStaticComponents @outputMode:"lint"
import { useMemo } from 'react';

function Component() {
  return useMemo(() => {
    let cached;
    const Dynamic = () => <div onClick={() => { cached = 1; }} />;
    return <Dynamic />;
  }, []);
}

function CapturedComponent() {
  const Dynamic = () => <div />;
  return useMemo(() => {
    let cached;
    return <Dynamic onClick={() => { cached = 1; }} />;
  }, [Dynamic]);
}

function Stable({ onClick }) {
  return <div onClick={onClick} />;
}

function AllowedGlobal() {
  return useMemo(() => {
    let cached;
    return <Stable onClick={() => { cached = 1; }} />;
  }, []);
}

function ReturnedCallback() {
  return useMemo(() => {
    let cached;
    return () => {
      const Dynamic = () => <div onClick={() => { cached = 1; }} />;
      return <Dynamic />;
    };
  }, []);
}

function DynamicResult({ useStable }) {
  const C = useMemo(() => {
    let cached;
    const read = () => (cached = 1);
    read();
    if (useStable) {
      return Stable;
    }
    return () => <div />;
  }, [useStable]);
  return <C />;
}
