import {useState} from 'react';
import {throwInput} from 'shared-runtime';

export const useFoot = ({value}) => {
  const [state, setState] = useState(null);
  if (state?.error !== value) {
    try {
      throwInput(value);
    } catch (err) {
      setState(_prevState => ({
        loading: false,
        error: err,
      }));
    }
  }
  return state?.error;
};

function Component({value}) {
  const error = useFoot({value});
  try {
    throwInput(error);
  } catch (err) {
    const read = () => err;
    err = err + '!';
    return read();
  }
}

export const FIXTURE_ENTRYPOINT = {
  fn: Component,
  params: [{value: 'first'}],
  sequentialRenders: [{value: 'first'}, {value: 'first'}, {value: 'second'}],
};
