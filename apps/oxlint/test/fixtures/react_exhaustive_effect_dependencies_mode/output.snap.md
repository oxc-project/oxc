# Exit code
1

# stdout
```
  x react(exhaustive-effect-dependencies): Found extra effect dependencies
   ,-[files/index.tsx:8:7]
 7 |     list.current?.scrollTo({ top: 0 });
 8 |   }, [page]);
   :       ^^|^
   :         `-- Unnecessary dependency `page`
 9 |   return <ul ref={list}>{rows.map((row) => <li key={row}>{row}</li>)}</ul>;
   `----
  help: Extra dependencies can cause an effect to fire more often than it should, resulting in performance problems such as excessive renders and side effects
  note: React Compiler skipped optimizing this component or hook. Additional guidance: https://react.dev/reference/eslint-plugin-react-hooks/lints/exhaustive-deps

  x react-hooks(exhaustive-deps): React Hook useEffect has a missing dependency: 'title'
    ,-[files/index.tsx:16:6]
 14 |   useEffect(() => {
 15 |     document.title = title;
    :                      ^^|^^
    :                        `-- useEffect uses `title` here
 16 |   }, []);
    :      ^^
 17 |   return null;
    `----
  help: Either include it or remove the dependency array.

Found 0 warnings and 2 errors.
Finished in Xms on 1 file with 2 rules using X threads.
```

# stderr
```
```
