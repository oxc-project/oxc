import { b } from './scc-b.js';
export const load = () => import('./scc-c.js');
export const a = b;
