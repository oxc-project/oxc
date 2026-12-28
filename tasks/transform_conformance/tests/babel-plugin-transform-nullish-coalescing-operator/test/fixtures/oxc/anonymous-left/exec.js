let calls = 0;
const value = function () {} ?? ++calls;
expect(value.name).toBe("");
expect(((async () => 1) ?? ++calls).name).toBe("");
expect(((function* () {}) ?? ++calls).name).toBe("");
expect(((class { static seen = this.name; }) ?? ++calls).seen).toBe("");
expect(((class Named {}) ?? ++calls).name).toBe("Named");
expect(calls).toBe(0);
