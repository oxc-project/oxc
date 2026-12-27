import { A, next } from "./values";
enum E { A = 1 }
enum E { B = A + 1, C = next() }
