describe('types', () => {
  it('has an assertion', () => {
    expect(1).toBe(1)
  })

  it('has no assertion', () => {})

  it.sequential('uses a Vitest-only modifier', () => {})
})
