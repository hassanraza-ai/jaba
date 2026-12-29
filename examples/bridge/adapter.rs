use std::{ffi::c_void, panic::catch_unwind, ptr, slice};

#[repr(C)]
pub struct Value {
    tag: i64,
    number: i64,
    data: *const c_void,
    len: usize,
}

// SAFETY: v1 supplies an initialized, correctly aligned and live array for
// this call and a unique output slot. Integer lists are bounded to 16 MiB.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn class_mean(args: *const Value, n: usize, out: *mut Value) -> i32 {
    if n != 1 || unsafe { (*args).tag } != 5 {
        return 2;
    }
    let a = unsafe { &*args };
    if a.len == 0 {
        return 10;
    }
    let xs = unsafe { slice::from_raw_parts(a.data.cast::<i64>(), a.len) };
    let Ok(average) = catch_unwind(|| {
        let sum: i128 = xs.iter().map(|&v| i128::from(v)).sum();
        i64::try_from(sum * 1_000_000 / a.len as i128).expect("mean overflow")
    }) else {
        return 10;
    };
    unsafe {
        out.write(Value {
            tag: 8,
            number: average,
            data: ptr::null(),
            len: 0,
        });
    }
    0
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn repeat_text(args: *const Value, n: usize, out: *mut Value) -> i32 {
    if n != 1 || unsafe { (*args).tag } != 4 {
        return 2;
    }
    let a = unsafe { &*args };
    let data = if a.len == 0 {
        ptr::null()
    } else {
        // SAFETY: v1 text is borrowed until the call returns. Copy it now.
        let s = unsafe { slice::from_raw_parts(a.data.cast::<u8>(), a.len) };
        Box::into_raw(s.to_vec().into_boxed_slice()).cast()
    };
    unsafe {
        out.write(Value {
            tag: 4,
            number: 0,
            data,
            len: a.len,
        })
    };
    0
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn jaba_v1_release(p: *mut Value) {
    // SAFETY: repeat_text created the only returned allocation.
    let v = unsafe { &mut *p };
    if v.tag == 4 && v.len > 0 {
        unsafe {
            drop(Box::from_raw(ptr::slice_from_raw_parts_mut(
                v.data as *mut u8,
                v.len,
            )))
        };
        v.data = ptr::null();
        v.len = 0;
    }
}
