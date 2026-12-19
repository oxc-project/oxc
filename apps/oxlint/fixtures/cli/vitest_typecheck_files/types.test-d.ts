describe('types', () => {
  it('a', () => {
    expectTypeOf(1).toEqualTypeOf<number>()
  })
  it('b', () => {
    expectTypeOf('').toEqualTypeOf<string>()
  })
})

describe.todo('pending')
