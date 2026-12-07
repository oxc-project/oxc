describe('types', () => {
  it('a', () => {
    expectTypeOf(1).toEqualTypeOf<number>()
  })
  it.skipIf(false)('b', () => {
    expectTypeOf('').toEqualTypeOf<string>()
  })
})
