use oxc_allocator::arena::Arena;

#[test]
#[cfg_attr(debug_assertions, ignore = "requires LLVM to eliminate the stack temporary")]
fn alloc_with_large_array() {
    let b = Arena::new();

    b.alloc_with(|| [4u8; 10_000_000]);
}

#[allow(dead_code)]
struct LargeStruct {
    small: usize,
    big1: [u8; 20_000_000],
    big2: [u8; 20_000_000],
    big3: [u8; 20_000_000],
}

#[test]
#[cfg_attr(debug_assertions, ignore = "requires LLVM to eliminate the stack temporary")]
fn alloc_with_large_struct() {
    let b = Arena::new();

    b.alloc_with(|| LargeStruct {
        small: 1,
        big1: [2; 20_000_000],
        big2: [3; 20_000_000],
        big3: [4; 20_000_000],
    });
}

#[test]
#[cfg_attr(debug_assertions, ignore = "requires LLVM to eliminate the stack temporary")]
fn alloc_with_large_tuple() {
    let b = Arena::new();

    b.alloc_with(|| {
        (
            1u32,
            LargeStruct {
                small: 2,
                big1: [3; 20_000_000],
                big2: [4; 20_000_000],
                big3: [5; 20_000_000],
            },
        )
    });
}

enum LargeEnum {
    Small,
    #[allow(dead_code)]
    Large([u8; 10_000_000]),
}

#[test]
#[cfg_attr(debug_assertions, ignore = "requires LLVM to eliminate the stack temporary")]
fn alloc_with_large_enum() {
    let b = Arena::new();

    b.alloc_with(|| LargeEnum::Small);
}

#[test]
#[cfg_attr(debug_assertions, ignore = "requires LLVM to eliminate the stack temporary")]
fn try_alloc_with_large_array() {
    let b = Arena::new();

    b.try_alloc_with(|| [4u8; 10_000_000]).unwrap();
}

#[test]
#[cfg_attr(debug_assertions, ignore = "requires LLVM to eliminate the stack temporary")]
fn try_alloc_with_large_struct() {
    let b = Arena::new();

    b.try_alloc_with(|| LargeStruct {
        small: 1,
        big1: [2; 20_000_000],
        big2: [3; 20_000_000],
        big3: [4; 20_000_000],
    })
    .unwrap();
}

#[test]
#[cfg_attr(debug_assertions, ignore = "requires LLVM to eliminate the stack temporary")]
fn try_alloc_with_large_tuple() {
    let b = Arena::new();

    b.try_alloc_with(|| {
        (
            1u32,
            LargeStruct {
                small: 2,
                big1: [3; 20_000_000],
                big2: [4; 20_000_000],
                big3: [5; 20_000_000],
            },
        )
    })
    .unwrap();
}

#[test]
#[cfg_attr(debug_assertions, ignore = "requires LLVM to eliminate the stack temporary")]
fn try_alloc_with_large_enum() {
    let b = Arena::new();

    b.try_alloc_with(|| LargeEnum::Small).unwrap();
}
