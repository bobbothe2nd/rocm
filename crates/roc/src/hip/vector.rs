#![allow(non_camel_case_types)]

use core::ops::{Deref, DerefMut};

pub type Complex32 = Vector<f32, 2>;
pub type Complex64 = Vector<f64, 2>;

#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct Vector<T, const N: usize>(pub [T; N]);

impl<T, const N: usize> Vector<T, N> {}

impl<T, const N: usize> Deref for Vector<T, N> {
    type Target = [T; N];

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<T, const N: usize> DerefMut for Vector<T, N> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

macro_rules! cvt_vec {
    ($ty:ty = [$repr:ty; $N:expr]) => {
        impl From<$ty> for Vector<$repr, $N> {
            fn from(value: $ty) -> Self {
                unsafe { ::core::mem::transmute(value) }
            }
        }

        impl AsRef<$ty> for Vector<$repr, $N> {
            fn as_ref(&self) -> &$ty {
                unsafe { &*::core::ptr::from_ref(self).cast() }
            }
        }

        impl AsMut<$ty> for Vector<$repr, $N> {
            fn as_mut(&mut self) -> &mut $ty {
                unsafe { &mut *::core::ptr::from_mut(self).cast() }
            }
        }

        impl From<Vector<$repr, $N>> for $ty {
            fn from(value: Vector<$repr, $N>) -> Self {
                unsafe { ::core::mem::transmute(value) }
            }
        }
    };
}

cvt_vec!(f32x1 = [f32; 1]);
cvt_vec!(f32x2 = [f32; 2]);
cvt_vec!(f32x3 = [f32; 3]);
cvt_vec!(f32x4 = [f32; 4]);

cvt_vec!(f64x1 = [f64; 1]);
cvt_vec!(f64x2 = [f64; 2]);
cvt_vec!(f64x3 = [f64; 3]);
cvt_vec!(f64x4 = [f64; 4]);

cvt_vec!(u8x1 = [u8; 1]);
cvt_vec!(u8x2 = [u8; 2]);
cvt_vec!(u8x3 = [u8; 3]);
cvt_vec!(u8x4 = [u8; 4]);

cvt_vec!(i8x1 = [i8; 1]);
cvt_vec!(i8x2 = [i8; 2]);
cvt_vec!(i8x3 = [i8; 3]);
cvt_vec!(i8x4 = [i8; 4]);

cvt_vec!(u16x1 = [u16; 1]);
cvt_vec!(u16x2 = [u16; 2]);
cvt_vec!(u16x3 = [u16; 3]);
cvt_vec!(u16x4 = [u16; 4]);

cvt_vec!(i16x1 = [i16; 1]);
cvt_vec!(i16x2 = [i16; 2]);
cvt_vec!(i16x3 = [i16; 3]);
cvt_vec!(i16x4 = [i16; 4]);

cvt_vec!(u32x1 = [u32; 1]);
cvt_vec!(u32x2 = [u32; 2]);
cvt_vec!(u32x3 = [u32; 3]);
cvt_vec!(u32x4 = [u32; 4]);

cvt_vec!(i32x1 = [i32; 1]);
cvt_vec!(i32x2 = [i32; 2]);
cvt_vec!(i32x3 = [i32; 3]);
cvt_vec!(i32x4 = [i32; 4]);

cvt_vec!(u64x1 = [u64; 1]);
cvt_vec!(u64x2 = [u64; 2]);
cvt_vec!(u64x3 = [u64; 3]);
cvt_vec!(u64x4 = [u64; 4]);

cvt_vec!(i64x1 = [i64; 1]);
cvt_vec!(i64x2 = [i64; 2]);
cvt_vec!(i64x3 = [i64; 3]);
cvt_vec!(i64x4 = [i64; 4]);

#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct u8x1 {
    pub x: u8,
}
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct u8x2 {
    pub x: u8,
    pub y: u8,
}
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct u8x3 {
    pub x: u8,
    pub y: u8,
    pub z: u8,
}
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct u8x4 {
    pub x: u8,
    pub y: u8,
    pub z: u8,
    pub w: u8,
}
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct i8x1 {
    pub x: i8,
}
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct i8x2 {
    pub x: i8,
    pub y: i8,
}
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct i8x3 {
    pub x: i8,
    pub y: i8,
    pub z: i8,
}
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct i8x4 {
    pub x: i8,
    pub y: i8,
    pub z: i8,
    pub w: i8,
}
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct u16x1 {
    pub x: u16,
}
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct u16x2 {
    pub x: u16,
    pub y: u16,
}
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct u16x3 {
    pub x: u16,
    pub y: u16,
    pub z: u16,
}
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct u16x4 {
    pub x: u16,
    pub y: u16,
    pub z: u16,
    pub w: u16,
}
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct i16x1 {
    pub x: i16,
}
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct i16x2 {
    pub x: i16,
    pub y: i16,
}
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct i16x3 {
    pub x: i16,
    pub y: i16,
    pub z: i16,
}
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct i16x4 {
    pub x: i16,
    pub y: i16,
    pub z: i16,
    pub w: i16,
}
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct u32x1 {
    pub x: u32,
}
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct u32x2 {
    pub x: u32,
    pub y: u32,
}
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct u32x3 {
    pub x: u32,
    pub y: u32,
    pub z: u32,
}
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct u32x4 {
    pub x: u32,
    pub y: u32,
    pub z: u32,
    pub w: u32,
}
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct i32x1 {
    pub x: i32,
}
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct i32x2 {
    pub x: i32,
    pub y: i32,
}
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct i32x3 {
    pub x: i32,
    pub y: i32,
    pub z: i32,
}
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct i32x4 {
    pub x: i32,
    pub y: i32,
    pub z: i32,
    pub w: i32,
}
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct u64x1 {
    pub x: u64,
}
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct u64x2 {
    pub x: u64,
    pub y: u64,
}
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct u64x3 {
    pub x: u64,
    pub y: u64,
    pub z: u64,
}
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct u64x4 {
    pub x: u64,
    pub y: u64,
    pub z: u64,
    pub w: u64,
}
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct i64x1 {
    pub x: i64,
}
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct i64x2 {
    pub x: i64,
    pub y: i64,
}
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct i64x3 {
    pub x: i64,
    pub y: i64,
    pub z: i64,
}
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct i64x4 {
    pub x: i64,
    pub y: i64,
    pub z: i64,
    pub w: i64,
}
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct f32x1 {
    pub x: f32,
}
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct f32x2 {
    pub x: f32,
    pub y: f32,
}
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct f32x3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct f32x4 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub w: f32,
}
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct f64x1 {
    pub x: f64,
}
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct f64x2 {
    pub x: f64,
    pub y: f64,
}
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct f64x3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct f64x4 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub w: f64,
}
