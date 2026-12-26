type A=([a=0 as ([a=0 as ([a=0 as ([a=0 as ([a=0 as ([a=0 as ([a=0 as ([a=0 as 1]) => 0]) => 0]) => 0]) => 0]) => 0]) => 0]) => 0]) => 0;
type B<T> = T extends (infer U extends string ? number : string) ? U : never;
