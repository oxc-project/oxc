import {createContext, useContext, useLayoutEffect, useRef} from 'react';
import {ValidateMemoization} from 'shared-runtime';

const ActionContext = createContext(null);

function Consumer({expected}) {
  const ctx = useContext(ActionContext);
  return (
    <ValidateMemoization
      inputs={[expected]}
      output={ctx}
      onlyCheckCompiled={true}
    />
  );
}

function Component({label, onAction}) {
  const listRef = useRef(null);
  useLayoutEffect(() => {
    void listRef.current;
  }, [label]);

  const handleAction = () => onAction();

  function renderContent({children}) {
    return (
      <div ref={listRef}>
        <span>{label}</span>
        <ActionContext value={{onAction: handleAction}}>
          {children}
        </ActionContext>
      </div>
    );
  }

  return renderContent({children: <Consumer expected={onAction} />});
}

const fn1 = () => 'one';
const fn2 = () => 'two';

export const FIXTURE_ENTRYPOINT = {
  fn: Component,
  params: [{label: 'a', onAction: fn1}],
  sequentialRenders: [
    {label: 'a', onAction: fn1},
    {label: 'b', onAction: fn1},
    {label: 'b', onAction: fn2},
    {label: 'c', onAction: fn2},
  ],
};
