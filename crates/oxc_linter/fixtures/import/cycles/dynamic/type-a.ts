import type { B } from './type-b.ts';
export type A = B;
export const load = () => import('./type-b.ts');
