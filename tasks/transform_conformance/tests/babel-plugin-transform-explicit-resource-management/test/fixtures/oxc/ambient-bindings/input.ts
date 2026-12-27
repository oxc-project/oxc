declare interface Service { run(): void }
declare var Service: new () => Service;
export { Service };

using resource = acquire();
export const result = read(resource);
