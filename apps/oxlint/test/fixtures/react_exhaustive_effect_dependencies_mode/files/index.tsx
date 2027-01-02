import { useEffect, useRef } from "react";

// `page` is listed but not read: the extra half, still reported with `extra-only`.
export function Results({ page, rows }: { page: number; rows: string[] }) {
  const list = useRef<HTMLUListElement>(null);
  useEffect(() => {
    list.current?.scrollTo({ top: 0 });
  }, [page]);
  return (
    <ul ref={list}>
      {rows.map((row) => (
        <li key={row}>{row}</li>
      ))}
    </ul>
  );
}

// `title` is read but not listed: the missing half, silenced by `extra-only`.
export function Title({ title }: { title: string }) {
  useEffect(() => {
    document.title = title;
  }, []);
  return null;
}
