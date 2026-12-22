import { mixin, Base, Other, live } from "./dependencies";
declare global {
  class Local extends mixin(Base) {}
}
declare module "./other" {
  class Extra extends mixin(Other) {}
}
live();
