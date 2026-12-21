// @outputMode:"lint" @invalidReanimatedTypeProvider @enableCustomTypeDefinitionForReanimated
import {useSharedValue} from 'react-native-reanimated';

function useValue() {
  return useSharedValue(0);
}

// Four queued functions trigger eager installation of provider types.
function A() { return null; }
function B() { return null; }
function C() { return null; }
