#[repr(C)]
#[derive(Copy, Clone, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct __BindgenBitfieldUnit<Storage> {
    storage: Storage,
}
impl<Storage> __BindgenBitfieldUnit<Storage> {
    #[inline]
    pub const fn new(storage: Storage) -> Self {
        Self { storage }
    }
}
impl<Storage> __BindgenBitfieldUnit<Storage>
where
    Storage: AsRef<[u8]> + AsMut<[u8]>,
{
    #[inline]
    fn extract_bit(byte: u8, index: usize) -> bool {
        let bit_index = if cfg!(target_endian = "big") {
            7 - (index % 8)
        } else {
            index % 8
        };
        let mask = 1 << bit_index;
        byte & mask == mask
    }
    #[inline]
    pub fn get_bit(&self, index: usize) -> bool {
        debug_assert!(index / 8 < self.storage.as_ref().len());
        let byte_index = index / 8;
        let byte = self.storage.as_ref()[byte_index];
        Self::extract_bit(byte, index)
    }
    #[inline]
    pub unsafe fn raw_get_bit(this: *const Self, index: usize) -> bool {
        debug_assert!(index / 8 < core::mem::size_of::<Storage>());
        let byte_index = index / 8;
        let byte = unsafe {
            *(core::ptr::addr_of!((*this).storage) as *const u8).offset(byte_index as isize)
        };
        Self::extract_bit(byte, index)
    }
    #[inline]
    fn change_bit(byte: u8, index: usize, val: bool) -> u8 {
        let bit_index = if cfg!(target_endian = "big") {
            7 - (index % 8)
        } else {
            index % 8
        };
        let mask = 1 << bit_index;
        if val {
            byte | mask
        } else {
            byte & !mask
        }
    }
    #[inline]
    pub fn set_bit(&mut self, index: usize, val: bool) {
        debug_assert!(index / 8 < self.storage.as_ref().len());
        let byte_index = index / 8;
        let byte = &mut self.storage.as_mut()[byte_index];
        *byte = Self::change_bit(*byte, index, val);
    }
    #[inline]
    pub unsafe fn raw_set_bit(this: *mut Self, index: usize, val: bool) {
        debug_assert!(index / 8 < core::mem::size_of::<Storage>());
        let byte_index = index / 8;
        let byte = unsafe {
            (core::ptr::addr_of_mut!((*this).storage) as *mut u8).offset(byte_index as isize)
        };
        unsafe { *byte = Self::change_bit(*byte, index, val) };
    }
    #[inline]
    pub fn get(&self, bit_offset: usize, bit_width: u8) -> u64 {
        debug_assert!(bit_width <= 64);
        debug_assert!(bit_offset / 8 < self.storage.as_ref().len());
        debug_assert!((bit_offset + (bit_width as usize) + 7) / 8 <= self.storage.as_ref().len());
        if bit_width == 0 {
            return 0;
        }
        let mut val = 0u64;
        let storage = self.storage.as_ref();
        let start_byte = bit_offset / 8;
        let bit_shift = bit_offset % 8;
        let bytes_needed = (bit_width as usize + bit_shift + 7) / 8;
        if cfg!(target_endian = "big") {
            for i in 0..bytes_needed {
                val |= (storage[start_byte + i].reverse_bits() as u64) << (i * 8);
            }
        } else {
            for i in 0..bytes_needed {
                val |= (storage[start_byte + i] as u64) << (i * 8);
            }
        }
        val >>= bit_shift;
        if bit_width < 64 {
            val &= (1u64 << bit_width) - 1;
        }
        if cfg!(target_endian = "big") {
            val = val.reverse_bits() >> (64 - bit_width as usize);
        }
        val
    }
    #[inline]
    pub unsafe fn raw_get(this: *const Self, bit_offset: usize, bit_width: u8) -> u64 {
        debug_assert!(bit_width <= 64);
        debug_assert!(bit_offset / 8 < core::mem::size_of::<Storage>());
        debug_assert!(
            (bit_offset + (bit_width as usize) + 7) / 8 <= core::mem::size_of::<Storage>()
        );
        if bit_width == 0 {
            return 0;
        }
        let mut val = 0u64;
        let start_byte = bit_offset / 8;
        let bit_shift = bit_offset % 8;
        let bytes_needed = (bit_width as usize + bit_shift + 7) / 8;
        let storage_ptr = unsafe { core::ptr::addr_of!((*this).storage) as *const u8 };
        if cfg!(target_endian = "big") {
            for i in 0..bytes_needed {
                let byte = unsafe { *storage_ptr.add(start_byte + i) };
                val |= (byte.reverse_bits() as u64) << (i * 8);
            }
        } else {
            for i in 0..bytes_needed {
                let byte = unsafe { *storage_ptr.add(start_byte + i) };
                val |= (byte as u64) << (i * 8);
            }
        }
        val >>= bit_shift;
        if bit_width < 64 {
            val &= (1u64 << bit_width) - 1;
        }
        if cfg!(target_endian = "big") {
            val = val.reverse_bits() >> (64 - bit_width as usize);
        }
        val
    }
    #[inline]
    pub fn set(&mut self, bit_offset: usize, bit_width: u8, val: u64) {
        debug_assert!(bit_width <= 64);
        debug_assert!(bit_offset / 8 < self.storage.as_ref().len());
        debug_assert!((bit_offset + (bit_width as usize) + 7) / 8 <= self.storage.as_ref().len());
        if bit_width == 0 {
            return;
        }
        let mut val = val;
        if bit_width < 64 {
            val &= (1u64 << bit_width) - 1;
        }
        if cfg!(target_endian = "big") {
            val = val.reverse_bits() >> (64 - bit_width as usize);
        }
        let storage = self.storage.as_mut();
        let start_byte = bit_offset / 8;
        let bit_shift = bit_offset % 8;
        let bytes_needed = (bit_width as usize + bit_shift + 7) / 8;
        val <<= bit_shift;
        let field_mask = if bit_width as usize + bit_shift >= 64 {
            !0u64 << bit_shift
        } else {
            ((1u64 << bit_width) - 1) << bit_shift
        };
        for i in 0..bytes_needed {
            let byte_val = (val >> (i * 8)) as u8;
            let byte_mask = (field_mask >> (i * 8)) as u8;
            if cfg!(target_endian = "big") {
                let byte = storage[start_byte + i].reverse_bits();
                let new_byte = (byte & !byte_mask) | (byte_val & byte_mask);
                storage[start_byte + i] = new_byte.reverse_bits();
            } else {
                storage[start_byte + i] =
                    (storage[start_byte + i] & !byte_mask) | (byte_val & byte_mask);
            }
        }
    }
    #[inline]
    pub unsafe fn raw_set(this: *mut Self, bit_offset: usize, bit_width: u8, val: u64) {
        debug_assert!(bit_width <= 64);
        debug_assert!(bit_offset / 8 < core::mem::size_of::<Storage>());
        debug_assert!(
            (bit_offset + (bit_width as usize) + 7) / 8 <= core::mem::size_of::<Storage>()
        );
        if bit_width == 0 {
            return;
        }
        let mut val = val;
        if bit_width < 64 {
            val &= (1u64 << bit_width) - 1;
        }
        if cfg!(target_endian = "big") {
            val = val.reverse_bits() >> (64 - bit_width as usize);
        }
        let start_byte = bit_offset / 8;
        let bit_shift = bit_offset % 8;
        let bytes_needed = (bit_width as usize + bit_shift + 7) / 8;
        val <<= bit_shift;
        let field_mask = if bit_width as usize + bit_shift >= 64 {
            !0u64 << bit_shift
        } else {
            ((1u64 << bit_width) - 1) << bit_shift
        };
        let storage_ptr = unsafe { core::ptr::addr_of_mut!((*this).storage) as *mut u8 };
        for i in 0..bytes_needed {
            let byte_val = (val >> (i * 8)) as u8;
            let byte_mask = (field_mask >> (i * 8)) as u8;
            let byte_ptr = unsafe { storage_ptr.add(start_byte + i) };
            if cfg!(target_endian = "big") {
                let byte = unsafe { (*byte_ptr).reverse_bits() };
                let new_byte = (byte & !byte_mask) | (byte_val & byte_mask);
                unsafe { *byte_ptr = new_byte.reverse_bits() };
            } else {
                unsafe { *byte_ptr = (*byte_ptr & !byte_mask) | (byte_val & byte_mask) };
            }
        }
    }
}
/// Const-generic methods for efficient bitfield access when offset and width
/// are known at compile time.
impl<const N: usize> __BindgenBitfieldUnit<[u8; N]> {
    /// Get a field using const generics for compile-time optimization.
    /// Uses native word size operations when the field fits in usize.
    #[inline]
    pub const fn get_const<const BIT_OFFSET: usize, const BIT_WIDTH: u8>(&self) -> u64 {
        debug_assert!(BIT_WIDTH <= 64);
        debug_assert!(BIT_OFFSET / 8 < N);
        debug_assert!((BIT_OFFSET + (BIT_WIDTH as usize) + 7) / 8 <= N);
        if BIT_WIDTH == 0 {
            return 0;
        }
        let start_byte = BIT_OFFSET / 8;
        let bit_shift = BIT_OFFSET % 8;
        let bytes_needed = (BIT_WIDTH as usize + bit_shift + 7) / 8;
        if BIT_WIDTH as usize + bit_shift <= usize::BITS as usize {
            let mut val = 0usize;
            if cfg!(target_endian = "big") {
                let mut i = 0;
                while i < bytes_needed {
                    val |= (self.storage[start_byte + i].reverse_bits() as usize) << (i * 8);
                    i += 1;
                }
            } else {
                let mut i = 0;
                while i < bytes_needed {
                    val |= (self.storage[start_byte + i] as usize) << (i * 8);
                    i += 1;
                }
            }
            val >>= bit_shift;
            if (BIT_WIDTH as u32) < usize::BITS {
                val &= (1usize << BIT_WIDTH) - 1;
            }
            if cfg!(target_endian = "big") {
                val = val.reverse_bits() >> (usize::BITS as usize - BIT_WIDTH as usize);
            }
            val as u64
        } else {
            let mut val = 0u64;
            if cfg!(target_endian = "big") {
                let mut i = 0;
                while i < bytes_needed {
                    val |= (self.storage[start_byte + i].reverse_bits() as u64) << (i * 8);
                    i += 1;
                }
            } else {
                let mut i = 0;
                while i < bytes_needed {
                    val |= (self.storage[start_byte + i] as u64) << (i * 8);
                    i += 1;
                }
            }
            val >>= bit_shift;
            if BIT_WIDTH < 64 {
                val &= (1u64 << BIT_WIDTH) - 1;
            }
            if cfg!(target_endian = "big") {
                val = val.reverse_bits() >> (64 - BIT_WIDTH as usize);
            }
            val
        }
    }
    /// Set a field using const generics for compile-time optimization.
    /// Uses native word size operations when the field fits in usize.
    #[inline]
    pub fn set_const<const BIT_OFFSET: usize, const BIT_WIDTH: u8>(&mut self, val: u64) {
        debug_assert!(BIT_WIDTH <= 64);
        debug_assert!(BIT_OFFSET / 8 < N);
        debug_assert!((BIT_OFFSET + (BIT_WIDTH as usize) + 7) / 8 <= N);
        if BIT_WIDTH == 0 {
            return;
        }
        let start_byte = BIT_OFFSET / 8;
        let bit_shift = BIT_OFFSET % 8;
        let bytes_needed = (BIT_WIDTH as usize + bit_shift + 7) / 8;
        if BIT_WIDTH as usize + bit_shift <= usize::BITS as usize {
            let mut val = val as usize;
            if (BIT_WIDTH as u32) < usize::BITS {
                val &= (1usize << BIT_WIDTH) - 1;
            }
            if cfg!(target_endian = "big") {
                val = val.reverse_bits() >> (usize::BITS as usize - BIT_WIDTH as usize);
            }
            val <<= bit_shift;
            let field_mask = if BIT_WIDTH as usize + bit_shift >= usize::BITS as usize {
                !0usize << bit_shift
            } else {
                ((1usize << BIT_WIDTH) - 1) << bit_shift
            };
            let mut i = 0;
            while i < bytes_needed {
                let byte_val = (val >> (i * 8)) as u8;
                let byte_mask = (field_mask >> (i * 8)) as u8;
                if cfg!(target_endian = "big") {
                    let byte = self.storage[start_byte + i].reverse_bits();
                    let new_byte = (byte & !byte_mask) | (byte_val & byte_mask);
                    self.storage[start_byte + i] = new_byte.reverse_bits();
                } else {
                    self.storage[start_byte + i] =
                        (self.storage[start_byte + i] & !byte_mask) | (byte_val & byte_mask);
                }
                i += 1;
            }
        } else {
            let mut val = val;
            if BIT_WIDTH < 64 {
                val &= (1u64 << BIT_WIDTH) - 1;
            }
            if cfg!(target_endian = "big") {
                val = val.reverse_bits() >> (64 - BIT_WIDTH as usize);
            }
            val <<= bit_shift;
            let field_mask = if BIT_WIDTH as usize + bit_shift >= 64 {
                !0u64 << bit_shift
            } else {
                ((1u64 << BIT_WIDTH) - 1) << bit_shift
            };
            let mut i = 0;
            while i < bytes_needed {
                let byte_val = (val >> (i * 8)) as u8;
                let byte_mask = (field_mask >> (i * 8)) as u8;
                if cfg!(target_endian = "big") {
                    let byte = self.storage[start_byte + i].reverse_bits();
                    let new_byte = (byte & !byte_mask) | (byte_val & byte_mask);
                    self.storage[start_byte + i] = new_byte.reverse_bits();
                } else {
                    self.storage[start_byte + i] =
                        (self.storage[start_byte + i] & !byte_mask) | (byte_val & byte_mask);
                }
                i += 1;
            }
        }
    }
    /// Raw pointer get using const generics for compile-time optimization.
    /// Uses native word size operations when the field fits in usize.
    #[inline]
    pub const unsafe fn raw_get_const<const BIT_OFFSET: usize, const BIT_WIDTH: u8>(
        this: *const Self,
    ) -> u64 {
        debug_assert!(BIT_WIDTH <= 64);
        debug_assert!(BIT_OFFSET / 8 < N);
        debug_assert!((BIT_OFFSET + (BIT_WIDTH as usize) + 7) / 8 <= N);
        if BIT_WIDTH == 0 {
            return 0;
        }
        let start_byte = BIT_OFFSET / 8;
        let bit_shift = BIT_OFFSET % 8;
        let bytes_needed = (BIT_WIDTH as usize + bit_shift + 7) / 8;
        let storage_ptr = unsafe { core::ptr::addr_of!((*this).storage) as *const u8 };
        if BIT_WIDTH as usize + bit_shift <= usize::BITS as usize {
            let mut val = 0usize;
            if cfg!(target_endian = "big") {
                let mut i = 0;
                while i < bytes_needed {
                    let byte = unsafe { *storage_ptr.add(start_byte + i) };
                    val |= (byte.reverse_bits() as usize) << (i * 8);
                    i += 1;
                }
            } else {
                let mut i = 0;
                while i < bytes_needed {
                    let byte = unsafe { *storage_ptr.add(start_byte + i) };
                    val |= (byte as usize) << (i * 8);
                    i += 1;
                }
            }
            val >>= bit_shift;
            if (BIT_WIDTH as u32) < usize::BITS {
                val &= (1usize << BIT_WIDTH) - 1;
            }
            if cfg!(target_endian = "big") {
                val = val.reverse_bits() >> (usize::BITS as usize - BIT_WIDTH as usize);
            }
            val as u64
        } else {
            let mut val = 0u64;
            if cfg!(target_endian = "big") {
                let mut i = 0;
                while i < bytes_needed {
                    let byte = unsafe { *storage_ptr.add(start_byte + i) };
                    val |= (byte.reverse_bits() as u64) << (i * 8);
                    i += 1;
                }
            } else {
                let mut i = 0;
                while i < bytes_needed {
                    let byte = unsafe { *storage_ptr.add(start_byte + i) };
                    val |= (byte as u64) << (i * 8);
                    i += 1;
                }
            }
            val >>= bit_shift;
            if BIT_WIDTH < 64 {
                val &= (1u64 << BIT_WIDTH) - 1;
            }
            if cfg!(target_endian = "big") {
                val = val.reverse_bits() >> (64 - BIT_WIDTH as usize);
            }
            val
        }
    }
    /// Raw pointer set using const generics for compile-time optimization.
    /// Uses native word size operations when the field fits in usize.
    #[inline]
    pub unsafe fn raw_set_const<const BIT_OFFSET: usize, const BIT_WIDTH: u8>(
        this: *mut Self,
        val: u64,
    ) {
        debug_assert!(BIT_WIDTH <= 64);
        debug_assert!(BIT_OFFSET / 8 < N);
        debug_assert!((BIT_OFFSET + (BIT_WIDTH as usize) + 7) / 8 <= N);
        if BIT_WIDTH == 0 {
            return;
        }
        let start_byte = BIT_OFFSET / 8;
        let bit_shift = BIT_OFFSET % 8;
        let bytes_needed = (BIT_WIDTH as usize + bit_shift + 7) / 8;
        let storage_ptr = this.cast::<[u8; N]>().cast::<u8>();
        if BIT_WIDTH as usize + bit_shift <= usize::BITS as usize {
            let mut val = val as usize;
            if (BIT_WIDTH as u32) < usize::BITS {
                val &= (1usize << BIT_WIDTH) - 1;
            }
            if cfg!(target_endian = "big") {
                val = val.reverse_bits() >> (usize::BITS as usize - BIT_WIDTH as usize);
            }
            val <<= bit_shift;
            let field_mask = if BIT_WIDTH as usize + bit_shift >= usize::BITS as usize {
                !0usize << bit_shift
            } else {
                ((1usize << BIT_WIDTH) - 1) << bit_shift
            };
            let mut i = 0;
            while i < bytes_needed {
                let byte_val = (val >> (i * 8)) as u8;
                let byte_mask = (field_mask >> (i * 8)) as u8;
                let byte_ptr = unsafe { storage_ptr.add(start_byte + i) };
                if cfg!(target_endian = "big") {
                    let byte = unsafe { (*byte_ptr).reverse_bits() };
                    let new_byte = (byte & !byte_mask) | (byte_val & byte_mask);
                    unsafe { *byte_ptr = new_byte.reverse_bits() };
                } else {
                    unsafe { *byte_ptr = (*byte_ptr & !byte_mask) | (byte_val & byte_mask) };
                }
                i += 1;
            }
        } else {
            let mut val = val;
            if BIT_WIDTH < 64 {
                val &= (1u64 << BIT_WIDTH) - 1;
            }
            if cfg!(target_endian = "big") {
                val = val.reverse_bits() >> (64 - BIT_WIDTH as usize);
            }
            val <<= bit_shift;
            let field_mask = if BIT_WIDTH as usize + bit_shift >= 64 {
                !0u64 << bit_shift
            } else {
                ((1u64 << BIT_WIDTH) - 1) << bit_shift
            };
            let mut i = 0;
            while i < bytes_needed {
                let byte_val = (val >> (i * 8)) as u8;
                let byte_mask = (field_mask >> (i * 8)) as u8;
                let byte_ptr = unsafe { storage_ptr.add(start_byte + i) };
                if cfg!(target_endian = "big") {
                    let byte = unsafe { (*byte_ptr).reverse_bits() };
                    let new_byte = (byte & !byte_mask) | (byte_val & byte_mask);
                    unsafe { *byte_ptr = new_byte.reverse_bits() };
                } else {
                    unsafe { *byte_ptr = (*byte_ptr & !byte_mask) | (byte_val & byte_mask) };
                }
                i += 1;
            }
        }
    }
}
#[derive(PartialEq, Eq, Copy, Clone, Debug, Hash)]
#[repr(C, align(8))]
pub struct __BindgenOpaqueArray8<T>(pub T);
impl<T: Copy + Default, const N: usize> Default for __BindgenOpaqueArray8<[T; N]> {
    fn default() -> Self {
        Self([<T as Default>::default(); N])
    }
}
#[repr(C)]
pub struct __BindgenUnionField<T>(::std::marker::PhantomData<T>);
impl<T> __BindgenUnionField<T> {
    #[inline]
    pub const fn new() -> Self {
        __BindgenUnionField(::std::marker::PhantomData)
    }
    #[inline]
    pub const unsafe fn as_ref(&self) -> &T {
        unsafe { ::std::mem::transmute(self) }
    }
    #[inline]
    pub const unsafe fn as_mut(&mut self) -> &mut T {
        unsafe { ::std::mem::transmute(self) }
    }
}
impl<T> ::std::default::Default for __BindgenUnionField<T> {
    #[inline]
    fn default() -> Self {
        Self::new()
    }
}
impl<T> ::std::clone::Clone for __BindgenUnionField<T> {
    #[inline]
    fn clone(&self) -> Self {
        *self
    }
}
impl<T> ::std::marker::Copy for __BindgenUnionField<T> {}
impl<T> ::std::fmt::Debug for __BindgenUnionField<T> {
    fn fmt(&self, fmt: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        fmt.write_str("__BindgenUnionField")
    }
}
impl<T> ::std::hash::Hash for __BindgenUnionField<T> {
    fn hash<H: ::std::hash::Hasher>(&self, _state: &mut H) {}
}
impl<T> ::std::cmp::PartialEq for __BindgenUnionField<T> {
    fn eq(&self, _other: &__BindgenUnionField<T>) -> bool {
        true
    }
}
impl<T> ::std::cmp::Eq for __BindgenUnionField<T> {}
pub type __time32_t = ::core::ffi::c_long;
pub type __time64_t = ::core::ffi::c_longlong;
pub type time_t = __time64_t;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct _timespec32 {
    pub tv_sec: __time32_t,
    pub tv_nsec: ::core::ffi::c_long,
}
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct _timespec64 {
    pub tv_sec: __time64_t,
    pub tv_nsec: ::core::ffi::c_long,
}
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct timespec {
    pub tv_sec: time_t,
    pub tv_nsec: ::core::ffi::c_long,
}
pub const _Mtx_plain: _bindgen_ty_15 = _bindgen_ty_15(1);
pub const _Mtx_try: _bindgen_ty_15 = _bindgen_ty_15(2);
pub const _Mtx_timed: _bindgen_ty_15 = _bindgen_ty_15(4);
pub const _Mtx_recursive: _bindgen_ty_15 = _bindgen_ty_15(256);
#[repr(transparent)]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct _bindgen_ty_15(pub ::core::ffi::c_int);
pub type _Atomic_wait_indirect_equal_callback_t = ::std::option::Option<
    unsafe extern "C" fn(
        _Storage: *const ::core::ffi::c_void,
        _Comparand: *mut ::core::ffi::c_void,
        _Size: usize,
        _Param: *mut ::core::ffi::c_void,
    ) -> bool,
>;
pub const _Atomic_memory_order_relaxed: _bindgen_ty_16 = _bindgen_ty_16(0);
pub const _Atomic_memory_order_consume: _bindgen_ty_16 = _bindgen_ty_16(1);
pub const _Atomic_memory_order_acquire: _bindgen_ty_16 = _bindgen_ty_16(2);
pub const _Atomic_memory_order_release: _bindgen_ty_16 = _bindgen_ty_16(3);
pub const _Atomic_memory_order_acq_rel: _bindgen_ty_16 = _bindgen_ty_16(4);
pub const _Atomic_memory_order_seq_cst: _bindgen_ty_16 = _bindgen_ty_16(5);
#[repr(transparent)]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct _bindgen_ty_16(pub ::core::ffi::c_int);
impl __std_win_error {}
#[repr(transparent)]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct __std_win_error(pub ::core::ffi::c_ulong);
#[repr(C)]
#[derive(Debug)]
pub struct __type_info_node {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct __std_type_info_data {
    pub _UndecoratedName: *const ::core::ffi::c_char,
    pub _DecoratedName: [::core::ffi::c_char; 1usize],
}
#[repr(C)]
#[derive(Debug)]
pub struct type_info {
    pub vtable_: *const ::core::ffi::c_void,
    pub _Data: __std_type_info_data,
}
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct _Collvec {
    pub _Page: ::core::ffi::c_uint,
    pub _LocaleName: *mut u16,
}
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct _Ctypevec {
    pub _Page: ::core::ffi::c_uint,
    pub _Table: *const ::core::ffi::c_short,
    pub _Delfl: ::core::ffi::c_int,
    pub _LocaleName: *mut u16,
}
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct _Cvtvec {
    pub _Page: ::core::ffi::c_uint,
    pub _Mbcurmax: ::core::ffi::c_uint,
    pub _Isclocale: ::core::ffi::c_int,
    pub _Isleadbyte: [::core::ffi::c_uchar; 32usize],
}
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct lconv {
    pub decimal_point: *mut ::core::ffi::c_char,
    pub thousands_sep: *mut ::core::ffi::c_char,
    pub grouping: *mut ::core::ffi::c_char,
    pub int_curr_symbol: *mut ::core::ffi::c_char,
    pub currency_symbol: *mut ::core::ffi::c_char,
    pub mon_decimal_point: *mut ::core::ffi::c_char,
    pub mon_thousands_sep: *mut ::core::ffi::c_char,
    pub mon_grouping: *mut ::core::ffi::c_char,
    pub positive_sign: *mut ::core::ffi::c_char,
    pub negative_sign: *mut ::core::ffi::c_char,
    pub int_frac_digits: ::core::ffi::c_char,
    pub frac_digits: ::core::ffi::c_char,
    pub p_cs_precedes: ::core::ffi::c_char,
    pub p_sep_by_space: ::core::ffi::c_char,
    pub n_cs_precedes: ::core::ffi::c_char,
    pub n_sep_by_space: ::core::ffi::c_char,
    pub p_sign_posn: ::core::ffi::c_char,
    pub n_sign_posn: ::core::ffi::c_char,
    pub _W_decimal_point: *mut u16,
    pub _W_thousands_sep: *mut u16,
    pub _W_int_curr_symbol: *mut u16,
    pub _W_currency_symbol: *mut u16,
    pub _W_mon_decimal_point: *mut u16,
    pub _W_mon_thousands_sep: *mut u16,
    pub _W_positive_sign: *mut u16,
    pub _W_negative_sign: *mut u16,
}
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct rocalution_AcceleratorVector {
    pub _address: u8,
}
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct rocalution_AcceleratorMatrix {
    pub _address: u8,
}
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct rocalution_HostMatrix {
    pub _address: u8,
}
#[doc(hidden)]
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct std_ofstream {
    _unused: [u8; 0],
}
/// Rocalution backend descriptor class
///
/// # Details
///
/// Backend descriptor - keeps information about the hardware - OpenMP (threads); HIP (blocksizes, handles, etc).
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct rocalution_Rocalution_Backend_Descriptor {
    /// set by initbackend();
    pub init: bool,
    /// current backend
    pub backend: ::core::ffi::c_int,
    /// Flag whether to use accelerator
    pub accelerator: bool,
    /// Flag whether to disable accelerator
    pub disable_accelerator: bool,
    /// OpenMP threads
    pub OpenMP_threads: ::core::ffi::c_int,
    /// OpenMP threads before ROCALUTION init
    pub OpenMP_def_threads: ::core::ffi::c_int,
    /// OpenMP max active levels (nested flag on Windows) before ROCALUTION init
    pub OpenMP_def_nested: ::core::ffi::c_int,
    /// Host affinity (true-yes/false-no)
    pub OpenMP_affinity: bool,
    /// Host threshold size
    pub OpenMP_threshold: i64,
    /// rocblas_handle casted in void **
    pub ROC_blas_handle: *mut ::core::ffi::c_void,
    /// rocsparse_handle casted in void **
    pub ROC_sparse_handle: *mut ::core::ffi::c_void,
    /// HIP dedault stream casted in void **
    pub HIP_stream_default: *mut ::core::ffi::c_void,
    /// HIP interior stream casted in void **
    pub HIP_stream_interior: *mut ::core::ffi::c_void,
    /// HIP ghost stream casted in void **
    pub HIP_stream_ghost: *mut ::core::ffi::c_void,
    /// HIP current stream casted in void **
    pub HIP_stream_current: *mut ::core::ffi::c_void,
    /// HIP device identifier
    pub HIP_dev: ::core::ffi::c_int,
    /// HIP warp size
    pub HIP_warp: ::core::ffi::c_int,
    /// HIP block size
    pub HIP_block_size: ::core::ffi::c_int,
    /// HIP max threads
    pub HIP_max_threads: ::core::ffi::c_int,
    /// HIP multiprocessor count
    pub HIP_num_procs: ::core::ffi::c_int,
    /// HIP thread per processor count
    pub HIP_threads_per_proc: ::core::ffi::c_int,
    /// MPI rank/id
    pub rank: ::core::ffi::c_int,
    /// Logging mode
    pub log_mode: ::core::ffi::c_int,
    /// Logging file
    pub log_file: *mut std_ofstream,
}
impl rocalution__rocalution_backend_id {
    pub const None: rocalution__rocalution_backend_id = rocalution__rocalution_backend_id(0);
    pub const HIP: rocalution__rocalution_backend_id = rocalution__rocalution_backend_id(1);
}
#[repr(transparent)]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct rocalution__rocalution_backend_id(pub ::core::ffi::c_int);
#[doc(hidden)]
#[repr(C)]
#[derive(Debug)]
pub struct rocalution_RocalutionObj {
    pub vtable_: *const ::core::ffi::c_void,
    pub global_obj_id_: usize,
}
#[doc(hidden)]
#[repr(C)]
#[derive(Debug)]
pub struct std_vector {
    pub _Mypair: u8,
}
#[doc(hidden)]
#[repr(C)]
#[derive(Debug)]
pub struct std_allocator {
    pub _address: u8,
}
#[doc(hidden)]
#[repr(C)]
#[derive(Debug)]
pub struct rocalution_Rocalution_Object_Data {
    pub all_obj: std_vector,
}
/// Base class for all operators and vectors
/// `ValueType` - can be int, float, double, std::complex<float> and
///                    std::complex<double>
#[repr(C)]
#[derive(Debug)]
pub struct rocalution_BaseRocalution {
    pub _base: rocalution_RocalutionObj,
    /// Name of the object
    pub object_name_: std_string,
    #[doc(hidden)]
    pub pm_: *const rocalution_ParallelManager,
    #[doc(hidden)]
    pub local_backend_: rocalution_Rocalution_Backend_Descriptor,
    #[doc(hidden)]
    pub asyncf_: bool,
}
#[doc(hidden)]
pub type std_string = std_basic_string;
#[repr(C)]
#[derive(Debug)]
pub union std_string_buffer {
    pub _Buf: [u8; 16],
    pub _Ptr: *mut u8,
}
#[repr(C)]
#[derive(Debug)]
pub struct std_basic_string {
    pub _Bx: std_string_buffer,
    pub _Mysize: usize,
    pub _Myres: usize,
}
#[repr(C)]
#[derive(Debug)]
pub struct rocalution_MRequest {
    _unused: [u8; 0],
}
/// Parallel Manager class
/// # Details
///
/// The parallel manager class handles the communication and the mapping of the global
/// operators Each global operator and vector need to be initialized with a valid
/// parallel manager in order to perform any operation. For many distributed simulations,
/// the underlying operator is already distributed. This information need to be passed to
/// the parallel manager.
#[repr(C)]
#[derive(Debug)]
pub struct rocalution_ParallelManager {
    pub _base: rocalution_RocalutionObj,
    pub comm_: *const ::core::ffi::c_void,
    pub rank_: ::core::ffi::c_int,
    pub num_procs_: ::core::ffi::c_int,
    pub global_nrow_: i64,
    pub global_ncol_: i64,
    pub local_nrow_: i64,
    pub local_ncol_: i64,
    pub recv_index_size_: ::core::ffi::c_int,
    pub send_index_size_: ::core::ffi::c_int,
    pub nrecv_: ::core::ffi::c_int,
    pub nsend_: ::core::ffi::c_int,
    pub recvs_: *mut ::core::ffi::c_int,
    pub sends_: *mut ::core::ffi::c_int,
    pub recv_offset_index_: *mut ::core::ffi::c_int,
    pub send_offset_index_: *mut ::core::ffi::c_int,
    pub boundary_index_: *mut ::core::ffi::c_int,
    pub boundary_buffer_: *mut i64,
    pub global_offset_: bool,
    pub global_row_offset_: *mut i64,
    pub global_col_offset_: *mut i64,
    pub ghost_to_global_map_: bool,
    pub ghost_mapping_: *mut i64,
    pub async_send_: ::core::ffi::c_int,
    pub async_recv_: ::core::ffi::c_int,
    pub recv_event_: *mut rocalution_MRequest,
    pub send_event_: *mut rocalution_MRequest,
}
/// Operator class
/// # Details
///
/// The Operator class defines the generic interface for applying an operator (e.g.
/// matrixor stencil) from/to global and local vectors.
/// `ValueType` - can be int, float, double, std::complex<float> and
///                     std::complex<double>
#[repr(C)]
#[derive(Debug)]
pub struct rocalution_Operator {
    pub _base: rocalution_BaseRocalution,
}
/// Vector class
/// # Details
///
/// The Vector class defines the generic interface for local and global vectors.
/// `ValueType` - can be int, float, double, std::complex<float> and
///                     std::complex<double>
#[repr(C)]
#[derive(Debug)]
pub struct rocalution_Vector {
    pub _base: rocalution_BaseRocalution,
}
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct rocalution_BaseVector {
    pub _address: u8,
}
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct rocalution_HostVector {
    pub _address: u8,
}
/// LocalVector class
/// # Details
/// A LocalVector is called local, because it will always stay on a single system. The
/// system can contain several CPUs via UMA or NUMA memory system or it can contain an
/// accelerator.
/// `ValueType` - can be int, float, double, std::complex<float> and
///                     std::complex<double>
#[repr(C)]
#[derive(Debug)]
pub struct rocalution_LocalVector {
    pub _base: rocalution_Vector,
    pub vector_: *mut rocalution_BaseVector,
    pub vector_host_: *mut rocalution_HostVector,
    pub vector_accel_: *mut rocalution_AcceleratorVector,
}
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct rocalution_mis_tuple {
    pub s: ::core::ffi::c_int,
    pub v: ::core::ffi::c_uint,
    pub i: ::core::ffi::c_int,
}
/// GlobalMatrix class
/// # Details
/// A GlobalMatrix is called global, because it can stay on a single or on multiple nodes
/// in anetwork. For this type of communication, MPI is used.
/// `ValueType` - can be int, float, double, std::complex<float> and
///                     std::complex<double>
/// A number of matrix formats are supported. These are CSR, BCSR, MCSR, COO, DIA, ELL, HYB, and DENSE.
/// For CSR type matrices, the column indices must be sorted in increasing order. For COO matrices, the row
/// indices must be sorted in increasing order. The function Check can be used to check whether a matrix
/// contains valid data. For CSR and COO matrices, the function Sort can be used to sort the row or column
/// indices respectively.
#[repr(C)]
#[derive(Debug)]
pub struct rocalution_GlobalMatrix<ValueType> {
    pub _phantom_0: ::std::marker::PhantomData<::std::cell::UnsafeCell<ValueType>>,
    pub _base: rocalution_Operator,
    pub pm_self_: *mut rocalution_ParallelManager,
    pub recv_boundary_: *mut ValueType,
    pub send_boundary_: *mut ValueType,
    pub recv_buffer_: rocalution_LocalVector,
    pub send_buffer_: rocalution_LocalVector,
    pub halo_: rocalution_LocalVector,
    pub nnz_: i64,
    pub matrix_interior_: rocalution_LocalMatrix,
    pub matrix_ghost_: rocalution_LocalMatrix,
}
impl rocalution__matrix_format {
    pub const DENSE: rocalution__matrix_format = rocalution__matrix_format(0);
    pub const CSR: rocalution__matrix_format = rocalution__matrix_format(1);
    pub const MCSR: rocalution__matrix_format = rocalution__matrix_format(2);
    pub const BCSR: rocalution__matrix_format = rocalution__matrix_format(3);
    pub const COO: rocalution__matrix_format = rocalution__matrix_format(4);
    pub const DIA: rocalution__matrix_format = rocalution__matrix_format(5);
    pub const ELL: rocalution__matrix_format = rocalution__matrix_format(6);
    pub const HYB: rocalution__matrix_format = rocalution__matrix_format(7);
}
#[repr(transparent)]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct rocalution__matrix_format(pub ::core::ffi::c_int);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct rocalution_MatrixCSR<ValueType, IndexType, PointerType> {
    pub _phantom_0: ::std::marker::PhantomData<::std::cell::UnsafeCell<ValueType>>,
    pub _phantom_1: ::std::marker::PhantomData<::std::cell::UnsafeCell<IndexType>>,
    pub _phantom_2: ::std::marker::PhantomData<::std::cell::UnsafeCell<PointerType>>,
    pub row_offset: *mut PointerType,
    pub col: *mut IndexType,
    pub val: *mut ValueType,
}
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct rocalution_MatrixMCSR<ValueType, IndexType> {
    pub _phantom_0: ::std::marker::PhantomData<::std::cell::UnsafeCell<ValueType>>,
    pub _phantom_1: ::std::marker::PhantomData<::std::cell::UnsafeCell<IndexType>>,
    pub row_offset: *mut IndexType,
    pub col: *mut IndexType,
    pub val: *mut ValueType,
}
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct rocalution_MatrixBCSR<ValueType, IndexType, Index> {
    pub _phantom_0: ::std::marker::PhantomData<::std::cell::UnsafeCell<ValueType>>,
    pub _phantom_1: ::std::marker::PhantomData<::std::cell::UnsafeCell<IndexType>>,
    pub _phantom_2: ::std::marker::PhantomData<::std::cell::UnsafeCell<Index>>,
    pub nrowb: Index,
    pub ncolb: Index,
    pub nnzb: i64,
    pub blockdim: Index,
    pub row_offset: *mut IndexType,
    pub col: *mut IndexType,
    pub val: *mut ValueType,
}
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct rocalution_MatrixCOO<ValueType, IndexType> {
    pub _phantom_0: ::std::marker::PhantomData<::std::cell::UnsafeCell<ValueType>>,
    pub _phantom_1: ::std::marker::PhantomData<::std::cell::UnsafeCell<IndexType>>,
    pub row: *mut IndexType,
    pub col: *mut IndexType,
    pub val: *mut ValueType,
}
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct rocalution_MatrixDIA<ValueType, IndexType, Index> {
    pub _phantom_0: ::std::marker::PhantomData<::std::cell::UnsafeCell<ValueType>>,
    pub _phantom_1: ::std::marker::PhantomData<::std::cell::UnsafeCell<IndexType>>,
    pub _phantom_2: ::std::marker::PhantomData<::std::cell::UnsafeCell<Index>>,
    pub num_diag: Index,
    pub offset: *mut IndexType,
    pub val: *mut ValueType,
}
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct rocalution_MatrixELL<ValueType, IndexType, Index> {
    pub _phantom_0: ::std::marker::PhantomData<::std::cell::UnsafeCell<ValueType>>,
    pub _phantom_1: ::std::marker::PhantomData<::std::cell::UnsafeCell<IndexType>>,
    pub _phantom_2: ::std::marker::PhantomData<::std::cell::UnsafeCell<Index>>,
    pub max_row: Index,
    pub col: *mut IndexType,
    pub val: *mut ValueType,
}
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct rocalution_MatrixHYB<ValueType, IndexType, Index> {
    pub _phantom_0: ::std::marker::PhantomData<::std::cell::UnsafeCell<ValueType>>,
    pub _phantom_1: ::std::marker::PhantomData<::std::cell::UnsafeCell<IndexType>>,
    pub _phantom_2: ::std::marker::PhantomData<::std::cell::UnsafeCell<Index>>,
    pub ELL: rocalution_MatrixELL<ValueType, IndexType, Index>,
    pub COO: rocalution_MatrixCOO<ValueType, IndexType>,
}
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct rocalution_MatrixDENSE<ValueType> {
    pub _phantom_0: ::std::marker::PhantomData<::std::cell::UnsafeCell<ValueType>>,
    pub val: *mut ValueType,
}
/// List of ItILU0 algorithms.
/// # Details
/// This is a list of supported algorithm types that are used to perform the ItILU0 preconditioner.
pub use self::rocalution__itilu0_alg as rocalution_ItILU0Algorithm;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct rocalution_BaseMatrix {
    pub _address: u8,
}
/// LocalMatrix class
/// # Details
/// A LocalMatrix is called local, because it will always stay on a single system. The
/// system can contain several CPUs via UMA or NUMA memory system or it can contain an
/// accelerator.
/// `ValueType` - can be int, float, double, std::complex<float> and
///                     std::complex<double>
/// A number of matrix formats are supported. These are CSR, BCSR, MCSR, COO, DIA, ELL, HYB, and DENSE.
/// For CSR type matrices, the column indices must be sorted in increasing order. For COO matrices, the row
/// indices must be sorted in increasing order. The function Check can be used to check whether a matrix
/// contains valid data. For CSR and COO matrices, the function Sort can be used to sort the row or column
/// indices respectively.
#[repr(C)]
#[derive(Debug)]
pub struct rocalution_LocalMatrix {
    pub _base: rocalution_Operator,
    pub matrix_: *mut rocalution_BaseMatrix,
    pub matrix_host_: *mut rocalution_HostMatrix,
    pub matrix_accel_: *mut rocalution_AcceleratorMatrix,
}
/// GlobalVector class
/// # Details
/// A GlobalVector is called global, because it can stay on a single or on multiple nodes
/// in anetwork. For this type of communication, MPI is used.
/// `ValueType` - can be int, float, double, std::complex<float> and
///                     std::complex<double>
#[repr(C)]
#[derive(Debug)]
pub struct rocalution_GlobalVector {
    pub _base: rocalution_Vector,
    pub vector_interior_: rocalution_LocalVector,
}
impl rocalution__stencil_type {
    pub const Laplace2D: rocalution__stencil_type = rocalution__stencil_type(0);
}
#[repr(transparent)]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct rocalution__stencil_type(pub ::core::ffi::c_int);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct rocalution_BaseStencil {
    pub _address: u8,
}
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct rocalution_HostStencil {
    pub _address: u8,
}
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct rocalution_AcceleratorStencil {
    pub _address: u8,
}
/// LocalStencil class
/// # Details
/// A LocalStencil is called local, because it will always stay on a single system. The
/// system can contain several CPUs via UMA or NUMA memory system or it can contain an
/// accelerator.
/// `ValueType` - can be int, float, double, std::complex<float> and
///                     std::complex<double>
#[repr(C)]
#[derive(Debug)]
pub struct rocalution_LocalStencil {
    pub _base: rocalution_Operator,
    pub object_name_: std_string,
    pub stencil_: *mut rocalution_BaseStencil,
    pub stencil_host_: *mut rocalution_HostStencil,
    pub stencil_accel_: *mut rocalution_AcceleratorStencil,
}
#[doc(hidden)]
#[repr(C)]
#[derive(Debug)]
pub struct rocalution_IterationControl {
    pub verb_: ::core::ffi::c_int,
    pub iteration_: ::core::ffi::c_int,
    pub init_res_: bool,
    pub initial_residual_: f64,
    pub absolute_tol_: f64,
    pub relative_tol_: f64,
    pub divergence_tol_: f64,
    pub minimum_iter_: ::core::ffi::c_int,
    pub maximum_iter_: ::core::ffi::c_int,
    pub reached_: ::core::ffi::c_int,
    pub residual_history_: std_vector,
    pub current_res_: f64,
    pub current_index_: i64,
    pub rec_: bool,
}
impl rocalution__tri_solver_alg {
    /// The default direct solver.
    pub const TriSolverAlg_Default: rocalution__tri_solver_alg = rocalution__tri_solver_alg(0);
    /// Iteratively solve triangular systems.
    pub const TriSolverAlg_Iterative: rocalution__tri_solver_alg = rocalution__tri_solver_alg(1);
}
#[repr(transparent)]
/// Triangular system solve algorithms
/// # Details
/// This is a list of algorithms to solve triangular systems
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct rocalution__tri_solver_alg(pub ::core::ffi::c_uint);
/// Triangular system solve algorithms
/// # Details
/// This is a list of algorithms to solve triangular systems
pub use self::rocalution__tri_solver_alg as rocalution_TriSolverAlg;
/// Descriptor class that controls the solving strategy.
#[repr(C)]
#[derive(Debug)]
pub struct rocalution_SolverDescr {
    pub vtable_: *const ::core::ffi::c_void,
    /// Triangular solver algorithm
    pub tri_solver_alg_: rocalution_TriSolverAlg,
    /// Maximum solver iterations
    pub itsolver_max_iter_: ::core::ffi::c_int,
    /// Solver tolerance
    pub itsolver_tol_: f64,
    /// Use tolerance as stopping criteria
    pub itsolver_use_tol_: bool,
}
/// Base class for all solvers and preconditioners.
/// `OperatorType` - can be LocalMatrix, GlobalMatrix or LocalStencil
/// `VectorType` - can be LocalVector or GlobalVector
/// `ValueType` - can be float, double, std::complex<float> or std::complex<double>
#[repr(C)]
#[derive(Debug)]
pub struct rocalution_Solver<OperatorType> {
    pub _phantom_0: ::std::marker::PhantomData<::std::cell::UnsafeCell<OperatorType>>,
    pub _base: rocalution_RocalutionObj,
    /// Pointer to the operator
    pub op_: *const OperatorType,
    /// Pointer to the defined preconditioner
    pub precond_: *mut rocalution_Solver<OperatorType>,
    /// Solver descriptor
    pub solver_descr_: rocalution_SolverDescr,
    /// Flag to store whether this solver is a preconditioner or not
    pub is_precond_: bool,
    /// Flag to store whether this solver is a smoother or not
    pub is_smoother_: bool,
    /// Flag == true after building the solver (e.g. Build())
    pub build_: bool,
    /// Permutation vector (used if the solver performs permutation/re-ordering techniques)
    pub permutation_: rocalution_LocalVector,
    /// Verbose flag
    pub verb_: ::core::ffi::c_int,
}
/// Base class for all linear iterative solvers.
/// `OperatorType` - can be LocalMatrix, GlobalMatrix or LocalStencil
/// `VectorType` - can be LocalVector or GlobalVector
/// `ValueType` - can be float, double, std::complex<float> or std::complex<double>
#[repr(C)]
#[derive(Debug)]
pub struct rocalution_IterativeLinearSolver<OperatorType> {
    pub _phantom_0: ::std::marker::PhantomData<::std::cell::UnsafeCell<OperatorType>>,
    pub _base: rocalution_Solver<OperatorType>,
    #[doc(hidden)]
    pub iter_ctrl_: rocalution_IterationControl,
    /// Residual norm type (i.e. L1, L2, L-infinity etc)
    pub res_norm_type_: ::core::ffi::c_int,
    /// Absolute maximum index of residual vector when using \\f$L_\\infty\\f$
    pub index_: i64,
}
/// Fixed-point iteration scheme.
/// `OperatorType` - can be LocalMatrix, GlobalMatrix or LocalStencil
/// `VectorType` - can be LocalVector or GlobalVector
/// `ValueType` - can be float, double, std::complex<float> or std::complex<double>
#[repr(C)]
#[derive(Debug)]
pub struct rocalution_FixedPoint<OperatorType, VectorType, ValueType> {
    pub _phantom_0: ::std::marker::PhantomData<::std::cell::UnsafeCell<OperatorType>>,
    pub _phantom_1: ::std::marker::PhantomData<::std::cell::UnsafeCell<VectorType>>,
    pub _phantom_2: ::std::marker::PhantomData<::std::cell::UnsafeCell<ValueType>>,
    pub _base: rocalution_IterativeLinearSolver<OperatorType>,
    /// Relaxation parameter
    pub omega_: ValueType,
    #[doc(hidden)]
    pub x_old_: VectorType,
    #[doc(hidden)]
    pub x_res_: VectorType,
}
/// Base class for all direct linear solvers.
/// `OperatorType` - can be LocalMatrix
/// `VectorType` - can be LocalVector
/// `ValueType` - can be float, double, std::complex<float> or std::complex<double>
#[repr(C)]
#[derive(Debug)]
pub struct rocalution_DirectLinearSolver<OperatorType> {
    pub _phantom_0: ::std::marker::PhantomData<::std::cell::UnsafeCell<OperatorType>>,
    pub _base: rocalution_Solver<OperatorType>,
}
/// Chebyshev iteration (acceleration) scheme.
/// `OperatorType` - can be LocalMatrix, GlobalMatrix or LocalStencil
/// `VectorType` - can be LocalVector or GlobalVector
/// `ValueType` - can be float, double, std::complex<float> or std::complex<double>
#[repr(C)]
#[derive(Debug)]
pub struct rocalution_Chebyshev<OperatorType, VectorType, ValueType> {
    pub _phantom_0: ::std::marker::PhantomData<::std::cell::UnsafeCell<OperatorType>>,
    pub _phantom_1: ::std::marker::PhantomData<::std::cell::UnsafeCell<VectorType>>,
    pub _phantom_2: ::std::marker::PhantomData<::std::cell::UnsafeCell<ValueType>>,
    pub _base: rocalution_IterativeLinearSolver<OperatorType>,
    pub init_lambda_: bool,
    pub lambda_min_: ValueType,
    pub lambda_max_: ValueType,
    pub r_: VectorType,
    pub z_: VectorType,
    pub p_: VectorType,
}
/// Matrix inversion direct solver based on QR decomposition.
/// `OperatorType` - can be LocalMatrix
/// `VectorType` - can be LocalVector
/// `ValueType` - can be float, double, std::complex<float> or std::complex<double>
#[repr(C)]
#[derive(Debug)]
pub struct rocalution_Inversion<OperatorType> {
    pub _phantom_0: ::std::marker::PhantomData<::std::cell::UnsafeCell<OperatorType>>,
    pub _base: rocalution_DirectLinearSolver<OperatorType>,
    pub inverse_: OperatorType,
}
/// LU decomposition direct solver.
/// `OperatorType` - can be LocalMatrix
/// `VectorType` - can be LocalVector
/// `ValueType` - can be float, double, std::complex<float> or std::complex<double>
#[repr(C)]
#[derive(Debug)]
pub struct rocalution_LU<OperatorType> {
    pub _phantom_0: ::std::marker::PhantomData<::std::cell::UnsafeCell<OperatorType>>,
    pub _base: rocalution_DirectLinearSolver<OperatorType>,
    pub lu_: OperatorType,
}
/// QR decomposition direct solver.
/// `OperatorType` - can be LocalMatrix
/// `VectorType` - can be LocalVector
/// `ValueType` - can be float, double, std::complex<float> or std::complex<double>
#[repr(C)]
#[derive(Debug)]
pub struct rocalution_QR<OperatorType> {
    pub _phantom_0: ::std::marker::PhantomData<::std::cell::UnsafeCell<OperatorType>>,
    pub _base: rocalution_DirectLinearSolver<OperatorType>,
    pub qr_: OperatorType,
}
/// Bi-Conjugate Gradient Stabilized method.
/// `OperatorType` - can be LocalMatrix, GlobalMatrix or LocalStencil
/// `VectorType` - can be LocalVector or GlobalVector
/// `ValueType` - can be float, double, std::complex<float> or std::complex<double>
#[repr(C)]
#[derive(Debug)]
pub struct rocalution_BiCGStab<OperatorType, VectorType> {
    pub _phantom_0: ::std::marker::PhantomData<::std::cell::UnsafeCell<OperatorType>>,
    pub _phantom_1: ::std::marker::PhantomData<::std::cell::UnsafeCell<VectorType>>,
    pub _base: rocalution_IterativeLinearSolver<OperatorType>,
    pub r_: VectorType,
    pub r0_: VectorType,
    pub p_: VectorType,
    pub q_: VectorType,
    pub t_: VectorType,
    pub v_: VectorType,
    pub z_: VectorType,
}
/// Bi-Conjugate Gradient Stabilized (l) method.
/// `OperatorType` - can be LocalMatrix or GlobalMatrix
/// `VectorType` - can be LocalVector or GlobalVector
/// `ValueType` - can be float, double, std::complex<float> or std::complex<double>
#[repr(C)]
#[derive(Debug)]
pub struct rocalution_BiCGStabl<OperatorType, VectorType, ValueType> {
    pub _phantom_0: ::std::marker::PhantomData<::std::cell::UnsafeCell<OperatorType>>,
    pub _phantom_1: ::std::marker::PhantomData<::std::cell::UnsafeCell<VectorType>>,
    pub _phantom_2: ::std::marker::PhantomData<::std::cell::UnsafeCell<ValueType>>,
    pub _base: rocalution_IterativeLinearSolver<OperatorType>,
    pub l_: ::core::ffi::c_int,
    pub gamma0_: *mut ValueType,
    pub gamma1_: *mut ValueType,
    pub gamma2_: *mut ValueType,
    pub sigma_: *mut ValueType,
    pub tau_: *mut *mut ValueType,
    pub r0_: VectorType,
    pub z_: VectorType,
    pub r_: *mut *mut VectorType,
    pub u_: *mut *mut VectorType,
}
/// Conjugate Gradient method for SPD linear systems.
/// `OperatorType` - can be LocalMatrix, GlobalMatrix or LocalStencil
/// `VectorType` - can be LocalVector or GlobalVector
/// `ValueType` - can be float, double, std::complex<float> or std::complex<double>
#[repr(C)]
#[derive(Debug)]
pub struct rocalution_CG<OperatorType, VectorType> {
    pub _phantom_0: ::std::marker::PhantomData<::std::cell::UnsafeCell<OperatorType>>,
    pub _phantom_1: ::std::marker::PhantomData<::std::cell::UnsafeCell<VectorType>>,
    pub _base: rocalution_IterativeLinearSolver<OperatorType>,
    pub r_: VectorType,
    pub z_: VectorType,
    pub p_: VectorType,
    pub q_: VectorType,
}
/// Conjugate Residual method for symmetric semi-positive definite systems.
/// `OperatorType` - can be LocalMatrix, GlobalMatrix or LocalStencil
/// `VectorType` - can be LocalVector or GlobalVector
/// `ValueType` - can be float, double, std::complex<float> or std::complex<double>
#[repr(C)]
#[derive(Debug)]
pub struct rocalution_CR<OperatorType, VectorType> {
    pub _phantom_0: ::std::marker::PhantomData<::std::cell::UnsafeCell<OperatorType>>,
    pub _phantom_1: ::std::marker::PhantomData<::std::cell::UnsafeCell<VectorType>>,
    pub _base: rocalution_IterativeLinearSolver<OperatorType>,
    pub r_: VectorType,
    pub z_: VectorType,
    pub t_: VectorType,
    pub p_: VectorType,
    pub q_: VectorType,
    pub v_: VectorType,
}
/// Flexible Conjugate Gradient method with variable preconditioner.
/// `OperatorType` - can be LocalMatrix or GlobalMatrix
/// `VectorType` - can be LocalVector or GlobalVector
/// `ValueType` - can be float, double, std::complex<float> or std::complex<double>
#[repr(C)]
#[derive(Debug)]
pub struct rocalution_FCG<OperatorType, VectorType> {
    pub _phantom_0: ::std::marker::PhantomData<::std::cell::UnsafeCell<OperatorType>>,
    pub _phantom_1: ::std::marker::PhantomData<::std::cell::UnsafeCell<VectorType>>,
    pub _base: rocalution_IterativeLinearSolver<OperatorType>,
    pub r_: VectorType,
    pub w_: VectorType,
    pub z_: VectorType,
    pub p_: VectorType,
    pub q_: VectorType,
}
/// Flexible Generalized Minimum Residual method with variable preconditioner.
/// `OperatorType` - can be LocalMatrix, GlobalMatrix or LocalStencil
/// `VectorType` - can be LocalVector or GlobalVector
/// `ValueType` - can be float, double, std::complex<float> or std::complex<double>
#[repr(C)]
#[derive(Debug)]
pub struct rocalution_FGMRES<OperatorType, VectorType, ValueType> {
    pub _phantom_0: ::std::marker::PhantomData<::std::cell::UnsafeCell<OperatorType>>,
    pub _phantom_1: ::std::marker::PhantomData<::std::cell::UnsafeCell<VectorType>>,
    pub _phantom_2: ::std::marker::PhantomData<::std::cell::UnsafeCell<ValueType>>,
    pub _base: rocalution_IterativeLinearSolver<OperatorType>,
    pub v_: *mut *mut VectorType,
    pub z_: *mut *mut VectorType,
    pub c_: *mut ValueType,
    pub s_: *mut ValueType,
    pub r_: *mut ValueType,
    pub H_: *mut ValueType,
    pub size_basis_: ::core::ffi::c_int,
}
/// Generalized Minimum Residual method with restart.
/// `OperatorType` - can be LocalMatrix, GlobalMatrix or LocalStencil
/// `VectorType` - can be LocalVector or GlobalVector
/// `ValueType` - can be float, double, std::complex<float> or std::complex<double>
#[repr(C)]
#[derive(Debug)]
pub struct rocalution_GMRES<OperatorType, VectorType, ValueType> {
    pub _phantom_0: ::std::marker::PhantomData<::std::cell::UnsafeCell<OperatorType>>,
    pub _phantom_1: ::std::marker::PhantomData<::std::cell::UnsafeCell<VectorType>>,
    pub _phantom_2: ::std::marker::PhantomData<::std::cell::UnsafeCell<ValueType>>,
    pub _base: rocalution_IterativeLinearSolver<OperatorType>,
    pub v_: *mut *mut VectorType,
    pub z_: VectorType,
    pub c_: *mut ValueType,
    pub s_: *mut ValueType,
    pub r_: *mut ValueType,
    pub H_: *mut ValueType,
    pub size_basis_: ::core::ffi::c_int,
}
/// Induced Dimension Reduction method.
/// `OperatorType` - can be LocalMatrix, GlobalMatrix or LocalStencil
/// `VectorType` - can be LocalVector or GlobalVector
/// `ValueType` - can be float, double, std::complex<float> or std::complex<double>
#[repr(C)]
#[derive(Debug)]
pub struct rocalution_IDR<OperatorType, VectorType, ValueType> {
    pub _phantom_0: ::std::marker::PhantomData<::std::cell::UnsafeCell<OperatorType>>,
    pub _phantom_1: ::std::marker::PhantomData<::std::cell::UnsafeCell<VectorType>>,
    pub _phantom_2: ::std::marker::PhantomData<::std::cell::UnsafeCell<ValueType>>,
    pub _base: rocalution_IterativeLinearSolver<OperatorType>,
    pub s_: ::core::ffi::c_int,
    pub seed_: ::core::ffi::c_ulonglong,
    pub kappa_: ValueType,
    pub c_: *mut ValueType,
    pub f_: *mut ValueType,
    pub M_: *mut ValueType,
    pub r_: VectorType,
    pub v_: VectorType,
    pub t_: VectorType,
    pub G_: *mut *mut VectorType,
    pub U_: *mut *mut VectorType,
    pub P_: *mut *mut VectorType,
}
/// Quasi-Minimal Residual Conjugate Gradient Stabilized method.
/// `OperatorType` - can be LocalMatrix or GlobalMatrix
/// `VectorType` - can be LocalVector or GlobalVector
/// `ValueType` - can be float, double, std::complex<float> or std::complex<double>
#[repr(C)]
#[derive(Debug)]
pub struct rocalution_QMRCGStab<OperatorType, VectorType> {
    pub _phantom_0: ::std::marker::PhantomData<::std::cell::UnsafeCell<OperatorType>>,
    pub _phantom_1: ::std::marker::PhantomData<::std::cell::UnsafeCell<VectorType>>,
    pub _base: rocalution_IterativeLinearSolver<OperatorType>,
    pub r0_: VectorType,
    pub r_: VectorType,
    pub t_: VectorType,
    pub p_: VectorType,
    pub v_: VectorType,
    pub d_: VectorType,
    pub z_: VectorType,
}
/// Mixed-precision defect-correction iterative solver.
/// `OperatorTypeH` - can be LocalMatrix
/// `VectorTypeH` - can be LocalVector
/// `ValueTypeH` - can be double
/// `OperatorTypeL` - can be LocalMatrix
/// `VectorTypeL` - can be LocalVector
/// `ValueTypeL` - can be float
#[repr(C)]
#[derive(Debug)]
pub struct rocalution_MixedPrecisionDC<OperatorTypeH, VectorTypeH, OperatorTypeL, VectorTypeL> {
    pub _phantom_0: ::std::marker::PhantomData<::std::cell::UnsafeCell<OperatorTypeH>>,
    pub _phantom_1: ::std::marker::PhantomData<::std::cell::UnsafeCell<VectorTypeH>>,
    pub _phantom_2: ::std::marker::PhantomData<::std::cell::UnsafeCell<OperatorTypeL>>,
    pub _phantom_3: ::std::marker::PhantomData<::std::cell::UnsafeCell<VectorTypeL>>,
    pub _base: rocalution_IterativeLinearSolver<OperatorTypeH>,
    pub Solver_L_: *mut rocalution_Solver<OperatorTypeL>,
    pub r_h_: VectorTypeH,
    pub r_l_: VectorTypeL,
    pub x_h_: *mut VectorTypeH,
    pub d_l_: VectorTypeL,
    pub d_h_: VectorTypeH,
    pub op_h_: *const OperatorTypeH,
    pub op_l_: *mut OperatorTypeL,
}
impl rocalution__cycle {
    pub const Vcycle: rocalution__cycle = rocalution__cycle(0);
    pub const Wcycle: rocalution__cycle = rocalution__cycle(1);
    pub const Kcycle: rocalution__cycle = rocalution__cycle(2);
    pub const Fcycle: rocalution__cycle = rocalution__cycle(3);
}
#[repr(transparent)]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct rocalution__cycle(pub ::core::ffi::c_int);
/// Base class for all multigrid solvers
/// Trottenberg2003
/// `OperatorType` - can be LocalMatrix or GlobalMatrix
/// `VectorType` - can be LocalVector or GlobalVector
/// `ValueType` - can be float, double, std::complex<float> or std::complex<double>
#[repr(C)]
#[derive(Debug)]
pub struct rocalution_BaseMultiGrid<OperatorType, VectorType> {
    pub _phantom_0: ::std::marker::PhantomData<::std::cell::UnsafeCell<OperatorType>>,
    pub _phantom_1: ::std::marker::PhantomData<::std::cell::UnsafeCell<VectorType>>,
    pub _base: rocalution_IterativeLinearSolver<OperatorType>,
    /// Number of levels in the hierarchy
    pub levels_: ::core::ffi::c_int,
    /// Host levels
    pub host_level_: ::core::ffi::c_int,
    /// Current level
    pub current_level_: ::core::ffi::c_int,
    /// Intergrid transfer scaling
    pub scaling_: bool,
    /// Number of pre-smoothing steps
    pub iter_pre_smooth_: ::core::ffi::c_int,
    /// Number of post-smoothing steps
    pub iter_post_smooth_: ::core::ffi::c_int,
    /// Cycle type
    pub cycle_: ::core::ffi::c_uint,
    /// K-cycle type
    pub kcycle_full_: bool,
    /// Residual norm
    pub res_norm_: f64,
    /// Operator hierarchy
    pub op_level_: *mut *mut OperatorType,
    /// Restriction operator hierarchy
    pub restrict_op_level_: *mut *mut OperatorType,
    /// Prolongation operator hierarchy
    pub prolong_op_level_: *mut *mut OperatorType,
    #[doc(hidden)]
    pub d_level_: *mut *mut VectorType,
    #[doc(hidden)]
    pub r_level_: *mut *mut VectorType,
    #[doc(hidden)]
    pub t_level_: *mut *mut VectorType,
    #[doc(hidden)]
    pub s_level_: *mut *mut VectorType,
    #[doc(hidden)]
    pub q_level_: *mut *mut VectorType,
    /// Transfer mapping
    pub trans_level_: *mut *mut rocalution_LocalVector,
    /// Coarse grid solver
    pub solver_coarse_: *mut rocalution_Solver<OperatorType>,
    /// Smoother for each level
    pub smoother_level_: *mut *mut rocalution_IterativeLinearSolver<OperatorType>,
}
impl rocalution__coarsening_strategy {
    pub const Greedy: rocalution__coarsening_strategy = rocalution__coarsening_strategy(0);
    pub const PMIS: rocalution__coarsening_strategy = rocalution__coarsening_strategy(1);
}
#[repr(transparent)]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct rocalution__coarsening_strategy(pub ::core::ffi::c_int);
pub use self::rocalution__coarsening_strategy as rocalution_CoarseningStrategy;
impl rocalution__interpolation_type {
    /// Direct interpolation
    pub const Direct: rocalution__interpolation_type = rocalution__interpolation_type(0);
    /// Extended+i interpolation
    pub const ExtPI: rocalution__interpolation_type = rocalution__interpolation_type(1);
    /// Extended+i interpolation
    pub const MMExtPI: rocalution__interpolation_type = rocalution__interpolation_type(2);
    /// Extended+e interpolation, needs no reverse couplings
    pub const MMExtPE: rocalution__interpolation_type = rocalution__interpolation_type(3);
}
#[repr(transparent)]
/// List of Ruge-Stueben AMG interpolation operators.
/// # Details
///  The matrix-matrix variants are built from sparse matrix-matrix products.
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct rocalution__interpolation_type(pub ::core::ffi::c_int);
/// List of Ruge-Stueben AMG interpolation operators.
/// # Details
///  The matrix-matrix variants are built from sparse matrix-matrix products.
pub use self::rocalution__interpolation_type as rocalution_InterpolationType;
impl rocalution__lumping_strategy {
    pub const AddWeakConnections: rocalution__lumping_strategy = rocalution__lumping_strategy(0);
    pub const SubtractWeakConnections: rocalution__lumping_strategy =
        rocalution__lumping_strategy(1);
}
#[repr(transparent)]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct rocalution__lumping_strategy(pub ::core::ffi::c_int);
pub use self::rocalution__lumping_strategy as rocalution_LumpingStrategy;
/// Base class for algebraic multigrid solvers.
/// `OperatorType` - can be LocalMatrix or GlobalMatrix
/// `VectorType` - can be LocalVector or GlobalVector
/// `ValueType` - can be float, double, std::complex<float> or std::complex<double>
#[repr(C)]
#[derive(Debug)]
pub struct rocalution_BaseAMG<OperatorType, VectorType> {
    pub _phantom_0: ::std::marker::PhantomData<::std::cell::UnsafeCell<OperatorType>>,
    pub _phantom_1: ::std::marker::PhantomData<::std::cell::UnsafeCell<VectorType>>,
    pub _base: rocalution_BaseMultiGrid<OperatorType, VectorType>,
    /// Maximal coarse grid size
    pub coarse_size_: ::core::ffi::c_int,
    /// Maximal number of levels
    pub max_levels_: ::core::ffi::c_int,
    /// Smoother is set manually or not
    pub set_sm_: bool,
    /// Smoother hierarchy
    pub sm_default_: *mut *mut rocalution_Solver<OperatorType>,
    /// Coarse grid solver is set manually or not
    pub set_s_: bool,
    /// Build flag for hierarchy
    pub hierarchy_: bool,
    /// Smoother operator format
    pub sm_format_: ::core::ffi::c_uint,
    /// Operator format
    pub op_format_: ::core::ffi::c_uint,
    /// Operator block dimension
    pub op_blockdim_: ::core::ffi::c_int,
}
/// Geometric multigrid solver with externally supplied hierarchy data.
/// `OperatorType` - can be LocalMatrix or GlobalMatrix
/// `VectorType` - can be LocalVector or GlobalVector
/// `ValueType` - can be float, double, std::complex<float> or std::complex<double>
#[repr(C)]
#[derive(Debug)]
pub struct rocalution_MultiGrid<OperatorType, VectorType> {
    pub _phantom_0: ::std::marker::PhantomData<::std::cell::UnsafeCell<OperatorType>>,
    pub _phantom_1: ::std::marker::PhantomData<::std::cell::UnsafeCell<VectorType>>,
    pub _base: rocalution_BaseMultiGrid<OperatorType, VectorType>,
}
impl rocalution__aggregation_ordering {
    pub const NoOrdering: rocalution__aggregation_ordering = rocalution__aggregation_ordering(0);
    pub const Connectivity: rocalution__aggregation_ordering = rocalution__aggregation_ordering(1);
    pub const CMK: rocalution__aggregation_ordering = rocalution__aggregation_ordering(2);
    pub const RCMK: rocalution__aggregation_ordering = rocalution__aggregation_ordering(3);
    pub const MIS: rocalution__aggregation_ordering = rocalution__aggregation_ordering(4);
    pub const MultiColoring: rocalution__aggregation_ordering = rocalution__aggregation_ordering(5);
}
#[repr(transparent)]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct rocalution__aggregation_ordering(pub ::core::ffi::c_int);
/// Pairwise Aggregation Algebraic MultiGrid method.
/// `OperatorType` - can be LocalMatrix or GlobalMatrix
/// `VectorType` - can be LocalVector or GlobalVector
/// `ValueType` - can be float, double, std::complex<float> or std::complex<double>
#[repr(C)]
#[derive(Debug)]
pub struct rocalution_PairwiseAMG<OperatorType, VectorType, ValueType> {
    pub _phantom_0: ::std::marker::PhantomData<::std::cell::UnsafeCell<OperatorType>>,
    pub _phantom_1: ::std::marker::PhantomData<::std::cell::UnsafeCell<VectorType>>,
    pub _phantom_2: ::std::marker::PhantomData<::std::cell::UnsafeCell<ValueType>>,
    pub _base: rocalution_BaseAMG<OperatorType, VectorType>,
    pub beta_: ValueType,
    pub coarsening_factor_: f64,
    pub aggregation_ordering_: ::core::ffi::c_uint,
    pub dim_level_: std_vector,
    pub Gsize_level_: std_vector,
    pub rGsize_level_: std_vector,
    pub rG_level_: std_vector,
}
/// Ruge-Stueben Algebraic MultiGrid method.
/// `OperatorType` - can be LocalMatrix
/// `VectorType` - can be LocalVector
/// `ValueType` - can be float, double, std::complex<float> or std::complex<double>
#[repr(C)]
#[derive(Debug)]
pub struct rocalution_RugeStuebenAMG<OperatorType, VectorType> {
    pub _phantom_0: ::std::marker::PhantomData<::std::cell::UnsafeCell<OperatorType>>,
    pub _phantom_1: ::std::marker::PhantomData<::std::cell::UnsafeCell<VectorType>>,
    pub _base: rocalution_BaseAMG<OperatorType, VectorType>,
    /// Coupling strength
    pub eps_: f32,
    /// Flag to limit FF interpolation
    pub FF1_: bool,
    /// Coarsening strategy
    pub coarsening_: rocalution_CoarseningStrategy,
    /// Interpolation type
    pub interpolation_: rocalution_InterpolationType,
    /// Interpolation truncation
    pub trunc_factor_: f32,
    pub p_max_elmts_: ::core::ffi::c_int,
}
/// Smoothed Aggregation Algebraic MultiGrid method.
/// `OperatorType` - can be LocalMatrix
/// `VectorType` - can be LocalVector
/// `ValueType` - can be float, double, std::complex<float> or std::complex<double>
#[repr(C)]
#[derive(Debug)]
pub struct rocalution_SAAMG<OperatorType, VectorType, ValueType> {
    pub _phantom_0: ::std::marker::PhantomData<::std::cell::UnsafeCell<OperatorType>>,
    pub _phantom_1: ::std::marker::PhantomData<::std::cell::UnsafeCell<VectorType>>,
    pub _phantom_2: ::std::marker::PhantomData<::std::cell::UnsafeCell<ValueType>>,
    pub _base: rocalution_BaseAMG<OperatorType, VectorType>,
    /// Coupling strength
    pub eps_: ValueType,
    /// Relaxation parameter
    pub relax_: ValueType,
    /// Coarsening strategy
    pub strat_: rocalution_CoarseningStrategy,
    /// Lumping strategy
    pub lumping_strat_: rocalution_LumpingStrategy,
}
/// Unsmoothed Aggregation Algebraic MultiGrid method.
/// `OperatorType` - can be LocalMatrix
/// `VectorType` - can be LocalVector
/// `ValueType` - can be float, double, std::complex<float> or std::complex<double>
#[repr(C)]
#[derive(Debug)]
pub struct rocalution_UAAMG<OperatorType, VectorType, ValueType> {
    pub _phantom_0: ::std::marker::PhantomData<::std::cell::UnsafeCell<OperatorType>>,
    pub _phantom_1: ::std::marker::PhantomData<::std::cell::UnsafeCell<VectorType>>,
    pub _phantom_2: ::std::marker::PhantomData<::std::cell::UnsafeCell<ValueType>>,
    pub _base: rocalution_BaseAMG<OperatorType, VectorType>,
    /// Coupling strength
    pub eps_: ValueType,
    /// Over-interpolation parameter for aggregation
    pub over_interp_: ValueType,
    /// Coarsening strategy
    pub strat_: rocalution_CoarseningStrategy,
}
/// Base class for all preconditioners
/// `OperatorType` - can be LocalMatrix or GlobalMatrix
/// `VectorType` - can be LocalVector or GlobalVector
/// `ValueType` - can be float, double, std::complex<float> or std::complex<double>
#[repr(C)]
#[derive(Debug)]
pub struct rocalution_Preconditioner<OperatorType> {
    pub _phantom_0: ::std::marker::PhantomData<::std::cell::UnsafeCell<OperatorType>>,
    pub _base: rocalution_Solver<OperatorType>,
}
/// Jacobi preconditioner for diagonally dominant linear systems.
/// `OperatorType` - can be LocalMatrix or GlobalMatrix
/// `VectorType` - can be LocalVector or GlobalVector
/// `ValueType` - can be float, double, std::complex<float> or std::complex<double>
#[repr(C)]
#[derive(Debug)]
pub struct rocalution_Jacobi<OperatorType, VectorType> {
    pub _phantom_0: ::std::marker::PhantomData<::std::cell::UnsafeCell<OperatorType>>,
    pub _phantom_1: ::std::marker::PhantomData<::std::cell::UnsafeCell<VectorType>>,
    pub _base: rocalution_Preconditioner<OperatorType>,
    pub inv_diag_entries_: VectorType,
}
/// Gauss-Seidel / Successive Over-Relaxation preconditioner.
/// `OperatorType` - can be LocalMatrix
/// `VectorType` - can be LocalVector
/// `ValueType` - can be float, double, std::complex<float> or std::complex<double>
#[repr(C)]
#[derive(Debug)]
pub struct rocalution_GS<OperatorType> {
    pub _phantom_0: ::std::marker::PhantomData<::std::cell::UnsafeCell<OperatorType>>,
    pub _base: rocalution_Preconditioner<OperatorType>,
    pub GS_: OperatorType,
}
/// Symmetric Gauss-Seidel / Symmetric Successive Over-Relaxation preconditioner.
/// `OperatorType` - can be LocalMatrix
/// `VectorType` - can be LocalVector
/// `ValueType` - can be float, double, std::complex<float> or std::complex<double>
#[repr(C)]
#[derive(Debug)]
pub struct rocalution_SGS<OperatorType, VectorType> {
    pub _phantom_0: ::std::marker::PhantomData<::std::cell::UnsafeCell<OperatorType>>,
    pub _phantom_1: ::std::marker::PhantomData<::std::cell::UnsafeCell<VectorType>>,
    pub _base: rocalution_Preconditioner<OperatorType>,
    pub SGS_: OperatorType,
    pub diag_entries_: VectorType,
    pub v_: VectorType,
}
/// Incomplete LU factorization preconditioner based on fill levels.
/// `OperatorType` - can be LocalMatrix
/// `VectorType` - can be LocalVector
/// `ValueType` - can be float, double, std::complex<float> or std::complex<double>
#[repr(C)]
#[derive(Debug)]
pub struct rocalution_ILU<OperatorType> {
    pub _phantom_0: ::std::marker::PhantomData<::std::cell::UnsafeCell<OperatorType>>,
    pub _base: rocalution_Preconditioner<OperatorType>,
    pub ILU_: OperatorType,
    pub p_: ::core::ffi::c_int,
    pub level_: bool,
}
impl rocalution__itilu0_alg {
    /// ASynchronous ITILU0 algorithm with in-place storage
    pub const Default: rocalution__itilu0_alg = rocalution__itilu0_alg(0);
    /// ASynchronous ITILU0 algorithm with in-place storage
    pub const AsyncInPlace: rocalution__itilu0_alg = rocalution__itilu0_alg(1);
    /// ASynchronous ITILU0 algorithm with explicit storage splitting
    pub const AsyncSplit: rocalution__itilu0_alg = rocalution__itilu0_alg(2);
    /// Synchronous ITILU0 algorithm with explicit storage splitting
    pub const SyncSplit: rocalution__itilu0_alg = rocalution__itilu0_alg(3);
    pub const SyncSplitFusion: rocalution__itilu0_alg = rocalution__itilu0_alg(4);
}
#[repr(transparent)]
/// List of ItILU0 algorithms.
/// # Details
///  This is a list of supported algorithm types that are used to perform the ItILU0 preconditioner.
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct rocalution__itilu0_alg(pub ::core::ffi::c_uint);
impl rocalution__itilu0_option {
    pub const Verbose: rocalution__itilu0_option = rocalution__itilu0_option(1);
    pub const StoppingCriteria: rocalution__itilu0_option = rocalution__itilu0_option(2);
    pub const ComputeNrmCorrection: rocalution__itilu0_option = rocalution__itilu0_option(4);
    pub const ComputeNrmResidual: rocalution__itilu0_option = rocalution__itilu0_option(8);
    pub const ConvergenceHistory: rocalution__itilu0_option = rocalution__itilu0_option(16);
    pub const COOFormat: rocalution__itilu0_option = rocalution__itilu0_option(32);
}
#[repr(transparent)]
/// List of ItILU0 options.
/// # Details
///  This is a list of supported options that are used to perform the ItILU0 preconditioner.
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct rocalution__itilu0_option(pub ::core::ffi::c_uint);
/// List of ItILU0 options.
/// # Details
///  This is a list of supported options that are used to perform the ItILU0 preconditioner.
pub use self::rocalution__itilu0_option as rocalution_ItILU0Option;
/// Iterative Incomplete LU factorization with zero fill-in and no pivoting.
/// `OperatorType` - can be LocalMatrix
/// `VectorType` - can be LocalVector
/// `ValueType` - can be float, double, std::complex<float> or std::complex<double>
#[repr(C)]
#[derive(Debug)]
pub struct rocalution_ItILU0<OperatorType> {
    pub _phantom_0: ::std::marker::PhantomData<::std::cell::UnsafeCell<OperatorType>>,
    pub _base: rocalution_Preconditioner<OperatorType>,
    pub ItILU0_: OperatorType,
    pub alg_: rocalution_ItILU0Algorithm,
    pub option_: ::core::ffi::c_int,
    pub maxiter_: ::core::ffi::c_int,
    pub tol_: f64,
    pub niter_: ::core::ffi::c_int,
    pub history_: *mut f64,
}
/// Incomplete LU factorization preconditioner based on a drop threshold.
/// `OperatorType` - can be LocalMatrix
/// `VectorType` - can be LocalVector
/// `ValueType` - can be float, double, std::complex<float> or std::complex<double>
#[repr(C)]
#[derive(Debug)]
pub struct rocalution_ILUT<OperatorType> {
    pub _phantom_0: ::std::marker::PhantomData<::std::cell::UnsafeCell<OperatorType>>,
    pub _base: rocalution_Preconditioner<OperatorType>,
    pub ILUT_: OperatorType,
    pub t_: f64,
    pub max_row_: ::core::ffi::c_int,
}
/// Incomplete Cholesky factorization preconditioner without fill-in.
/// `OperatorType` - can be LocalMatrix
/// `VectorType` - can be LocalVector
/// `ValueType` - can be float, double, std::complex<float> or std::complex<double>
#[repr(C)]
#[derive(Debug)]
pub struct rocalution_IC<OperatorType, VectorType> {
    pub _phantom_0: ::std::marker::PhantomData<::std::cell::UnsafeCell<OperatorType>>,
    pub _phantom_1: ::std::marker::PhantomData<::std::cell::UnsafeCell<VectorType>>,
    pub _base: rocalution_Preconditioner<OperatorType>,
    pub IC_: OperatorType,
    pub inv_diag_entries_: VectorType,
}
/// Preconditioner that cycles through a sequence of preconditioners.
/// `OperatorType` - can be LocalMatrix
/// `VectorType` - can be LocalVector
/// `ValueType` - can be float, double, std::complex<float> or std::complex<double>
#[repr(C)]
#[derive(Debug)]
pub struct rocalution_VariablePreconditioner<OperatorType> {
    pub _phantom_0: ::std::marker::PhantomData<::std::cell::UnsafeCell<OperatorType>>,
    pub _base: rocalution_Preconditioner<OperatorType>,
    pub num_precond_: ::core::ffi::c_int,
    pub counter_: ::core::ffi::c_int,
    pub precond_: *mut *mut rocalution_Solver<OperatorType>,
}
/// Approximate inverse Chebyshev polynomial preconditioner.
/// `OperatorType` - can be LocalMatrix
/// `VectorType` - can be LocalVector
/// `ValueType` - can be float, double, std::complex<float> or std::complex<double>
#[repr(C)]
#[derive(Debug)]
pub struct rocalution_AIChebyshev<OperatorType, ValueType> {
    pub _phantom_0: ::std::marker::PhantomData<::std::cell::UnsafeCell<OperatorType>>,
    pub _phantom_1: ::std::marker::PhantomData<::std::cell::UnsafeCell<ValueType>>,
    pub _base: rocalution_Preconditioner<OperatorType>,
    pub AIChebyshev_: OperatorType,
    pub p_: ::core::ffi::c_int,
    pub lambda_min_: ValueType,
    pub lambda_max_: ValueType,
}
/// Factorized Sparse Approximate Inverse preconditioner for SPD systems.
/// `OperatorType` - can be LocalMatrix
/// `VectorType` - can be LocalVector
/// `ValueType` - can be float, double, std::complex<float> or std::complex<double>
#[repr(C)]
#[derive(Debug)]
pub struct rocalution_FSAI<OperatorType, VectorType> {
    pub _phantom_0: ::std::marker::PhantomData<::std::cell::UnsafeCell<OperatorType>>,
    pub _phantom_1: ::std::marker::PhantomData<::std::cell::UnsafeCell<VectorType>>,
    pub _base: rocalution_Preconditioner<OperatorType>,
    pub FSAI_L_: OperatorType,
    pub FSAI_LT_: OperatorType,
    pub t_: VectorType,
    pub matrix_power_: ::core::ffi::c_int,
    pub external_pattern_: bool,
    pub matrix_pattern_: *const OperatorType,
    pub op_mat_format_: bool,
    pub precond_mat_format_: ::core::ffi::c_uint,
    pub format_block_dim_: ::core::ffi::c_int,
}
/// Sparse Approximate Inverse preconditioner.
/// `OperatorType` - can be LocalMatrix
/// `VectorType` - can be LocalVector
/// `ValueType` - can be float, double, std::complex<float> or std::complex<double>
#[repr(C)]
#[derive(Debug)]
pub struct rocalution_SPAI<OperatorType> {
    pub _phantom_0: ::std::marker::PhantomData<::std::cell::UnsafeCell<OperatorType>>,
    pub _base: rocalution_Preconditioner<OperatorType>,
    pub SPAI_: OperatorType,
    pub op_mat_format_: bool,
    pub precond_mat_format_: ::core::ffi::c_uint,
    pub format_block_dim_: ::core::ffi::c_int,
}
/// Truncated Neumann Series preconditioner.
/// `OperatorType` - can be LocalMatrix
/// `VectorType` - can be LocalVector
/// `ValueType` - can be float, double, std::complex<float> or std::complex<double>
#[repr(C)]
#[derive(Debug)]
pub struct rocalution_TNS<OperatorType, VectorType> {
    pub _phantom_0: ::std::marker::PhantomData<::std::cell::UnsafeCell<OperatorType>>,
    pub _phantom_1: ::std::marker::PhantomData<::std::cell::UnsafeCell<VectorType>>,
    pub _base: rocalution_Preconditioner<OperatorType>,
    pub L_: OperatorType,
    pub LT_: OperatorType,
    pub TNS_: OperatorType,
    pub Dinv_: VectorType,
    pub tmp1_: VectorType,
    pub tmp2_: VectorType,
    pub op_mat_format_: bool,
    pub precond_mat_format_: ::core::ffi::c_uint,
    pub format_block_dim_: ::core::ffi::c_int,
    pub impl_: bool,
}
/// Additive Schwarz preconditioner.
/// `OperatorType` - can be LocalMatrix
/// `VectorType` - can be LocalVector
/// `ValueType` - can be float, double, std::complex<float> or std::complex<double>
#[repr(C)]
#[derive(Debug)]
pub struct rocalution_AS<OperatorType, VectorType> {
    pub _phantom_0: ::std::marker::PhantomData<::std::cell::UnsafeCell<OperatorType>>,
    pub _phantom_1: ::std::marker::PhantomData<::std::cell::UnsafeCell<VectorType>>,
    pub _base: rocalution_Preconditioner<OperatorType>,
    /// Number of blocks
    pub num_blocks_: ::core::ffi::c_int,
    /// Overlap
    pub overlap_: ::core::ffi::c_int,
    /// Position
    pub pos_: *mut ::core::ffi::c_int,
    /// Sizes including overlap
    pub sizes_: *mut ::core::ffi::c_int,
    /// Preconditioner for each block
    pub local_precond_: *mut *mut rocalution_Solver<OperatorType>,
    /// Local operator
    pub local_mat_: *mut *mut OperatorType,
    /// r
    pub r_: *mut *mut VectorType,
    /// z
    pub z_: *mut *mut VectorType,
    /// weights
    pub weight_: VectorType,
}
/// Restricted Additive Schwarz preconditioner.
/// `OperatorType` - can be LocalMatrix
/// `VectorType` - can be LocalVector
/// `ValueType` - can be float, double, std::complex<float> or std::complex<double>
#[repr(C)]
#[derive(Debug)]
pub struct rocalution_RAS<OperatorType, VectorType> {
    pub _phantom_0: ::std::marker::PhantomData<::std::cell::UnsafeCell<OperatorType>>,
    pub _phantom_1: ::std::marker::PhantomData<::std::cell::UnsafeCell<VectorType>>,
    pub _base: rocalution_AS<OperatorType, VectorType>,
}
/// Block-Jacobi (MPI) preconditioner wrapping a local preconditioner.
/// `OperatorType` - can be GlobalMatrix
/// `VectorType` - can be GlobalVector
/// `ValueType` - can be float, double, std::complex<float> or std::complex<double>
#[repr(C)]
#[derive(Debug)]
pub struct rocalution_BlockJacobi<OperatorType> {
    pub _phantom_0: ::std::marker::PhantomData<::std::cell::UnsafeCell<OperatorType>>,
    pub _base: rocalution_Preconditioner<OperatorType>,
    pub local_precond_: *mut rocalution_Solver<rocalution_LocalMatrix>,
}
/// Block preconditioner for vector-field problems.
/// `OperatorType` - can be LocalMatrix
/// `VectorType` - can be LocalVector
/// `ValueType` - can be float, double, std::complex<float> or std::complex<double>
#[repr(C)]
#[derive(Debug)]
pub struct rocalution_BlockPreconditioner<OperatorType, VectorType> {
    pub _phantom_0: ::std::marker::PhantomData<::std::cell::UnsafeCell<OperatorType>>,
    pub _phantom_1: ::std::marker::PhantomData<::std::cell::UnsafeCell<VectorType>>,
    pub _base: rocalution_Preconditioner<OperatorType>,
    /// The operator decomposition
    pub A_block_: *mut *mut *mut OperatorType,
    /// The operator of the last block
    pub A_last_: *mut OperatorType,
    /// The precond matrix in CSR or not
    pub op_mat_format_: bool,
    /// The precond matrix format
    pub precond_mat_format_: ::core::ffi::c_uint,
    /// Solution vector of each block
    pub x_block_: *mut *mut VectorType,
    /// Temporary vector objects
    pub tmp_block_: *mut *mut VectorType,
    /// Solution vector
    pub x_: VectorType,
    /// Number of blocks
    pub num_blocks_: ::core::ffi::c_int,
    /// Block sizes
    pub block_sizes_: *mut ::core::ffi::c_int,
    /// Diagonal solvers
    pub D_solver_: *mut *mut rocalution_Solver<OperatorType>,
    /// Flag if diagonal solves enabled
    pub diag_solve_: bool,
}
/// Base class for multi-colored preconditioners.
/// `OperatorType` - can be LocalMatrix
/// `VectorType` - can be LocalVector
/// `ValueType` - can be float, double, std::complex<float> or std::complex<double>
#[repr(C)]
#[derive(Debug)]
pub struct rocalution_MultiColored<OperatorType, VectorType> {
    pub _phantom_0: ::std::marker::PhantomData<::std::cell::UnsafeCell<OperatorType>>,
    pub _phantom_1: ::std::marker::PhantomData<::std::cell::UnsafeCell<VectorType>>,
    pub _base: rocalution_Preconditioner<OperatorType>,
    /// Operator for analyzing
    pub analyzer_op_: *mut OperatorType,
    /// Preconditioner
    pub preconditioner_: *mut OperatorType,
    /// Preconditioner for each block
    pub preconditioner_block_: *mut *mut *mut OperatorType,
    /// Solution vector for each block
    pub x_block_: *mut *mut VectorType,
    /// Diagonal for each block
    pub diag_block_: *mut *mut VectorType,
    /// Solution vector
    pub x_: VectorType,
    /// Diagonal
    pub diag_: VectorType,
    /// Diagonal solver
    pub diag_solver_: *mut *mut rocalution_Solver<OperatorType>,
    /// Number of blocks
    pub num_blocks_: ::core::ffi::c_int,
    /// Block sizes
    pub block_sizes_: *mut ::core::ffi::c_int,
    /// Keep the precond matrix in CSR or not
    pub op_mat_format_: bool,
    /// Precond matrix format
    pub precond_mat_format_: ::core::ffi::c_uint,
    /// Matrix format block dimension
    pub format_block_dim_: ::core::ffi::c_int,
    /// Decompose the preconditioner into blocks or not
    pub decomp_: bool,
}
/// Multi-colored Symmetric Gauss-Seidel / SSOR preconditioner.
/// `OperatorType` - can be LocalMatrix
/// `VectorType` - can be LocalVector
/// `ValueType` - can be float, double, std::complex<float> or std::complex<double>
#[repr(C)]
#[derive(Debug)]
pub struct rocalution_MultiColoredSGS<OperatorType, VectorType, ValueType> {
    pub _phantom_0: ::std::marker::PhantomData<::std::cell::UnsafeCell<OperatorType>>,
    pub _phantom_1: ::std::marker::PhantomData<::std::cell::UnsafeCell<VectorType>>,
    pub _phantom_2: ::std::marker::PhantomData<::std::cell::UnsafeCell<ValueType>>,
    pub _base: rocalution_MultiColored<OperatorType, VectorType>,
    /// Relaxation parameter
    pub omega_: ValueType,
}
/// Multi-colored Gauss-Seidel / SOR preconditioner.
/// `OperatorType` - can be LocalMatrix
/// `VectorType` - can be LocalVector
/// `ValueType` - can be float, double, std::complex<float> or std::complex<double>
#[repr(C)]
#[derive(Debug)]
pub struct rocalution_MultiColoredGS<OperatorType, VectorType, ValueType> {
    pub _phantom_0: ::std::marker::PhantomData<::std::cell::UnsafeCell<OperatorType>>,
    pub _phantom_1: ::std::marker::PhantomData<::std::cell::UnsafeCell<VectorType>>,
    pub _phantom_2: ::std::marker::PhantomData<::std::cell::UnsafeCell<ValueType>>,
    pub _base: rocalution_MultiColoredSGS<OperatorType, VectorType, ValueType>,
}
/// Multi-colored Incomplete LU factorization preconditioner.
/// `OperatorType` - can be LocalMatrix
/// `VectorType` - can be LocalVector
/// `ValueType` - can be float, double, std::complex<float> or std::complex<double>
#[repr(C)]
#[derive(Debug)]
pub struct rocalution_MultiColoredILU<OperatorType, VectorType> {
    pub _phantom_0: ::std::marker::PhantomData<::std::cell::UnsafeCell<OperatorType>>,
    pub _phantom_1: ::std::marker::PhantomData<::std::cell::UnsafeCell<VectorType>>,
    pub _base: rocalution_MultiColored<OperatorType, VectorType>,
    /// power(q) pattern parameter
    pub q_: ::core::ffi::c_int,
    /// p-levels parameter
    pub p_: ::core::ffi::c_int,
    /// Perform factorization with levels or not
    pub level_: bool,
    /// Number of non-zeros
    pub nnz_: i64,
}
/// Multi-elimination Incomplete LU factorization preconditioner.
/// `OperatorType` - can be LocalMatrix
/// `VectorType` - can be LocalVector
/// `ValueType` - can be float, double, std::complex<float> or std::complex<double>
#[repr(C)]
#[derive(Debug)]
pub struct rocalution_MultiElimination<OperatorType, VectorType> {
    pub _phantom_0: ::std::marker::PhantomData<::std::cell::UnsafeCell<OperatorType>>,
    pub _phantom_1: ::std::marker::PhantomData<::std::cell::UnsafeCell<VectorType>>,
    pub _base: rocalution_Preconditioner<OperatorType>,
    /// A_ is decomposed into \\f$[D,F;E,C]\\f$, where \\f$AA=C-ED^{-1}F\\f$ and
/// 
/// \\f$E=ED^{-1}\\f$
    pub A_: OperatorType,
    /// Operator \\$D\\$
    pub D_: OperatorType,
    /// Operator \\$E\\$
    pub E_: OperatorType,
    /// Operator \\$F\\$
    pub F_: OperatorType,
    /// Operator \\$C\\$
    pub C_: OperatorType,
    /// \\f$AA=C-ED^{-1}F\\f$
    pub AA_: OperatorType,
    /// The sizes of the AA_ matrix
    pub AA_nrow_: i64,
    /// The sizes of the AA_ matrix
    pub AA_nnz_: i64,
    /// Keep the precond matrix in CSR or not
    pub op_mat_format_: bool,
    /// Precond matrix format
    pub precond_mat_format_: ::core::ffi::c_uint,
    /// Matrix format block dimension
    pub format_block_dim_: ::core::ffi::c_int,
    /// Vector x_
    pub x_: VectorType,
    /// Vector x_1_
    pub x_1_: VectorType,
    /// Vector x_2_
    pub x_2_: VectorType,
    /// Vector rhs_
    pub rhs_: VectorType,
    /// Vector rhs_1_
    pub rhs_1_: VectorType,
    /// Vector rhs_2_
    pub rhs_2_: VectorType,
    /// AA me preconditioner
    pub AA_me_: *mut rocalution_MultiElimination<OperatorType, VectorType>,
    /// AA solver
    pub AA_solver_: *mut rocalution_Solver<OperatorType>,
    /// Diagonal solver init flag
    pub diag_solver_init_: bool,
    /// Level
    pub level_: ::core::ffi::c_int,
    /// Drop off
    pub drop_off_: f64,
    /// Inverse diagonal
    pub inv_vec_D_: VectorType,
    /// Diagonal
    pub vec_D_: VectorType,
    /// Permutation vector
    pub permutation_: rocalution_LocalVector,
    /// Size
    pub size_: ::core::ffi::c_int,
}
/// Diagonal Jacobi preconditioner for saddle-point problems.
/// `OperatorType` - can be LocalMatrix
/// `VectorType` - can be LocalVector
/// `ValueType` - can be float, double, std::complex<float> or std::complex<double>
#[repr(C)]
#[derive(Debug)]
pub struct rocalution_DiagJacobiSaddlePointPrecond<OperatorType, VectorType> {
    pub _phantom_0: ::std::marker::PhantomData<::std::cell::UnsafeCell<OperatorType>>,
    pub _phantom_1: ::std::marker::PhantomData<::std::cell::UnsafeCell<VectorType>>,
    pub _base: rocalution_Preconditioner<OperatorType>,
    /// A_ is decomposed into \\f$[K,F;E,0]\\f$
    pub A_: OperatorType,
    /// Operator \\f$K\\f$
    pub K_: OperatorType,
    /// Operator \\f$S\\f$
    pub S_: OperatorType,
    /// The sizes of the \\f$K\\f$ matrix
    pub K_nrow_: ::core::ffi::c_int,
    /// The sizes of the \\f$K\\f$ matrix
    pub K_nnz_: ::core::ffi::c_int,
    /// Keep the precond matrix in CSR or not
    pub op_mat_format_: bool,
    /// Precond matrix format
    pub precond_mat_format_: ::core::ffi::c_uint,
    /// Vector x_
    pub x_: VectorType,
    /// Vector x_1_
    pub x_1_: VectorType,
    /// Vector x_2_
    pub x_2_: VectorType,
    /// Vector x_1tmp_
    pub x_1tmp_: VectorType,
    /// Vector rhs_
    pub rhs_: VectorType,
    /// Vector rhs_1_
    pub rhs_1_: VectorType,
    /// Vector rhs_2_
    pub rhs_2_: VectorType,
    /// Solver for \\f$K\\f$
    pub K_solver_: *mut rocalution_Solver<OperatorType>,
    /// Solver for \\f$S\\f$
    pub S_solver_: *mut rocalution_Solver<OperatorType>,
    /// Permutation vector
    pub permutation_: rocalution_LocalVector,
    /// Size
    pub size_: ::core::ffi::c_int,
}
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct _C_double_complex {
    pub _Val: [f64; 2usize],
}
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct _C_float_complex {
    pub _Val: [f32; 2usize],
}
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct _C_ldouble_complex {
    pub _Val: [f64; 2usize],
}
pub type GlobalType = i64;
pub type LocalType = i64;
pub type PtrType = i64;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct __crt_locale_data {
    pub _address: u8,
}
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct __crt_multibyte_data {
    pub _address: u8,
}
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct _bindgen_ty_1 {
    pub _address: u8,
}
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct _bindgen_ty_2 {
    pub _address: u8,
}
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct _bindgen_ty_3 {
    pub _address: u8,
}
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct _bindgen_ty_4 {
    pub _address: u8,
}
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct _bindgen_ty_5 {
    pub _address: u8,
}
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct _bindgen_ty_6 {
    pub _address: u8,
}
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct _bindgen_ty_7 {
    pub _address: u8,
}
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct _bindgen_ty_8 {
    pub _address: u8,
}
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct _bindgen_ty_9 {
    pub _address: u8,
}
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct _bindgen_ty_10 {
    pub _address: u8,
}
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct _bindgen_ty_11 {
    pub _address: u8,
}
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct _bindgen_ty_12 {
    pub _address: u8,
}
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct _bindgen_ty_13 {
    pub _address: u8,
}
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct _bindgen_ty_14 {
    pub _address: u8,
}
