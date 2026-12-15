#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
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
        if val { byte | mask } else { byte & !mask }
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
impl hipJitOption {
    /// CUDA Only Maximum registers may be used in a thread,
    /// passed to compiler
    pub const hipJitOptionMaxRegisters: hipJitOption = hipJitOption(0);
    /// CUDA Only Number of thread per block
    pub const hipJitOptionThreadsPerBlock: hipJitOption = hipJitOption(1);
    /// CUDA Only Value for total wall clock time
    pub const hipJitOptionWallTime: hipJitOption = hipJitOption(2);
    /// CUDA Only Pointer to the buffer with logged information
    pub const hipJitOptionInfoLogBuffer: hipJitOption = hipJitOption(3);
    /// CUDA Only Size of the buffer in bytes for logged info
    pub const hipJitOptionInfoLogBufferSizeBytes: hipJitOption = hipJitOption(4);
    /// CUDA Only Pointer to the buffer with logged error(s)
    pub const hipJitOptionErrorLogBuffer: hipJitOption = hipJitOption(5);
    /// CUDA Only Size of the buffer in bytes for logged
    /// error(s)
    pub const hipJitOptionErrorLogBufferSizeBytes: hipJitOption = hipJitOption(6);
    /// Value of optimization level for generated codes, acceptable
    /// options -O0, -O1, -O2, -O3
    pub const hipJitOptionOptimizationLevel: hipJitOption = hipJitOption(7);
    /// CUDA Only The target context, which is the default
    pub const hipJitOptionTargetFromContext: hipJitOption = hipJitOption(8);
    /// CUDA Only JIT target
    pub const hipJitOptionTarget: hipJitOption = hipJitOption(9);
    /// CUDA Only Fallback strategy
    pub const hipJitOptionFallbackStrategy: hipJitOption = hipJitOption(10);
    /// CUDA Only Generate debug information
    pub const hipJitOptionGenerateDebugInfo: hipJitOption = hipJitOption(11);
    /// CUDA Only Generate log verbose
    pub const hipJitOptionLogVerbose: hipJitOption = hipJitOption(12);
    /// CUDA Only Generate line number information
    pub const hipJitOptionGenerateLineInfo: hipJitOption = hipJitOption(13);
    /// CUDA Only Set cache mode
    pub const hipJitOptionCacheMode: hipJitOption = hipJitOption(14);
    /// @deprecated CUDA Only New SM3X option.
    pub const hipJitOptionSm3xOpt: hipJitOption = hipJitOption(15);
    /// CUDA Only Set fast compile
    pub const hipJitOptionFastCompile: hipJitOption = hipJitOption(16);
    /// CUDA Only Array of device symbol names to be relocated to the
    /// host
    pub const hipJitOptionGlobalSymbolNames: hipJitOption = hipJitOption(17);
    /// CUDA Only Array of host addresses to be relocated to the
    /// device
    pub const hipJitOptionGlobalSymbolAddresses: hipJitOption = hipJitOption(18);
    /// CUDA Only Number of symbol count.
    pub const hipJitOptionGlobalSymbolCount: hipJitOption = hipJitOption(19);
    /// @deprecated CUDA Only Enable link-time optimization for device code
    pub const hipJitOptionLto: hipJitOption = hipJitOption(20);
    /// @deprecated CUDA Only Set single-precision denormals.
    pub const hipJitOptionFtz: hipJitOption = hipJitOption(21);
    /// @deprecated CUDA Only Set single-precision floating-point division
    /// and reciprocals
    pub const hipJitOptionPrecDiv: hipJitOption = hipJitOption(22);
    /// @deprecated CUDA Only Set single-precision floating-point square root
    pub const hipJitOptionPrecSqrt: hipJitOption = hipJitOption(23);
    /// @deprecated CUDA Only Enable floating-point multiplies and
    /// adds/subtracts operations
    pub const hipJitOptionFma: hipJitOption = hipJitOption(24);
    /// CUDA Only Generates Position Independent code
    pub const hipJitOptionPositionIndependentCode: hipJitOption = hipJitOption(25);
    /// CUDA Only Hints to JIT compiler the minimum number of CTAs frin
    /// kernel's grid to be mapped to SM
    pub const hipJitOptionMinCTAPerSM: hipJitOption = hipJitOption(26);
    /// CUDA only Maximum number of threads in a thread block
    pub const hipJitOptionMaxThreadsPerBlock: hipJitOption = hipJitOption(27);
    /// Cuda only Override Directive values
    pub const hipJitOptionOverrideDirectiveValues: hipJitOption = hipJitOption(28);
    /// Number of options
    pub const hipJitOptionNumOptions: hipJitOption = hipJitOption(29);
    /// Hip Only Linker options to be passed on to compiler
    pub const hipJitOptionIRtoISAOptExt: hipJitOption = hipJitOption(10000);
    /// Hip Only Count of linker options to be passed on to compiler
    pub const hipJitOptionIRtoISAOptCountExt: hipJitOption = hipJitOption(10001);
}
#[repr(transparent)]
/// hipJitOption
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipJitOption(pub ::core::ffi::c_int);
impl hipJitInputType {
    /// Cuda only Input cubin
    pub const hipJitInputCubin: hipJitInputType = hipJitInputType(0);
    /// Cuda only Input PTX
    pub const hipJitInputPtx: hipJitInputType = hipJitInputType(1);
    /// Cuda Only Input FAT Binary
    pub const hipJitInputFatBinary: hipJitInputType = hipJitInputType(2);
    /// Cuda Only Host Object with embedded device code
    pub const hipJitInputObject: hipJitInputType = hipJitInputType(3);
    /// Cuda Only Archive of Host Objects with embedded
    /// device code
    pub const hipJitInputLibrary: hipJitInputType = hipJitInputType(4);
    /// @deprecated Cuda only High Level intermediate
    /// code for LTO
    pub const hipJitInputNvvm: hipJitInputType = hipJitInputType(5);
    /// Count of Legacy Input Types
    pub const hipJitNumLegacyInputTypes: hipJitInputType = hipJitInputType(6);
    /// HIP Only LLVM Bitcode or IR assembly
    pub const hipJitInputLLVMBitcode: hipJitInputType = hipJitInputType(100);
    /// HIP Only LLVM Clang Bundled Code
    pub const hipJitInputLLVMBundledBitcode: hipJitInputType = hipJitInputType(101);
    /// HIP Only LLVM Archive of Bundled Bitcode
    pub const hipJitInputLLVMArchivesOfBundledBitcode: hipJitInputType = hipJitInputType(102);
    /// HIP Only SPIRV Code Object
    pub const hipJitInputSpirv: hipJitInputType = hipJitInputType(103);
    /// Count of Input Types
    pub const hipJitNumInputTypes: hipJitInputType = hipJitInputType(10);
}
#[repr(transparent)]
/// hipJitInputType
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipJitInputType(pub ::core::ffi::c_int);
impl hipJitCacheMode {
    pub const hipJitCacheOptionNone: hipJitCacheMode = hipJitCacheMode(0);
    pub const hipJitCacheOptionCG: hipJitCacheMode = hipJitCacheMode(1);
    pub const hipJitCacheOptionCA: hipJitCacheMode = hipJitCacheMode(2);
}
#[repr(transparent)]
/// hipJitCacheMode
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipJitCacheMode(pub ::core::ffi::c_int);
impl hipJitFallback {
    pub const hipJitPreferPTX: hipJitFallback = hipJitFallback(0);
    pub const hipJitPreferBinary: hipJitFallback = hipJitFallback(1);
}
#[repr(transparent)]
/// hipJitFallback
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipJitFallback(pub ::core::ffi::c_int);
impl hipLibraryOption_e {
    pub const hipLibraryHostUniversalFunctionAndDataTable: hipLibraryOption_e =
        hipLibraryOption_e(0);
    pub const hipLibraryBinaryIsPreserved: hipLibraryOption_e = hipLibraryOption_e(1);
}
#[repr(transparent)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipLibraryOption_e(pub ::core::ffi::c_int);
pub use self::hipLibraryOption_e as hipLibraryOption;
/// @defgroup GlobalDefs Global enum and defines
/// @{
/// /
/// /**
/// hipDeviceArch_t
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct hipDeviceArch_t {
    pub _bindgen_align: [u32; 0],
    pub _bitfield_1: __BindgenBitfieldUnit<[u8; 3usize]>,
    pub __bindgen_padding_0: u8,
}
impl hipDeviceArch_t {
    #[inline]
    #[allow(unnecessary_transmutes)]
    pub fn hasGlobalInt32Atomics(&self) -> ::core::ffi::c_uint {
        unsafe { ::std::mem::transmute(self._bitfield_1.get_const::<0usize, 1u8>() as u32) }
    }
    #[inline]
    #[allow(unnecessary_transmutes)]
    pub fn set_hasGlobalInt32Atomics(&mut self, val: ::core::ffi::c_uint) {
        unsafe {
            let val: u32 = ::std::mem::transmute(val);
            self._bitfield_1.set_const::<0usize, 1u8>(val as u64)
        }
    }
    #[inline]
    #[allow(unnecessary_transmutes)]
    pub unsafe fn hasGlobalInt32Atomics_raw(this: *const Self) -> ::core::ffi::c_uint {
        unsafe {
            ::std::mem::transmute(
                <__BindgenBitfieldUnit<[u8; 3usize]>>::raw_get_const::<0usize, 1u8>(
                    ::std::ptr::addr_of!((*this)._bitfield_1),
                ) as u32,
            )
        }
    }
    #[inline]
    #[allow(unnecessary_transmutes)]
    pub unsafe fn set_hasGlobalInt32Atomics_raw(this: *mut Self, val: ::core::ffi::c_uint) {
        unsafe {
            let val: u32 = ::std::mem::transmute(val);
            <__BindgenBitfieldUnit<[u8; 3usize]>>::raw_set_const::<0usize, 1u8>(
                ::std::ptr::addr_of_mut!((*this)._bitfield_1),
                val as u64,
            )
        }
    }
    #[inline]
    #[allow(unnecessary_transmutes)]
    pub fn hasGlobalFloatAtomicExch(&self) -> ::core::ffi::c_uint {
        unsafe { ::std::mem::transmute(self._bitfield_1.get_const::<1usize, 1u8>() as u32) }
    }
    #[inline]
    #[allow(unnecessary_transmutes)]
    pub fn set_hasGlobalFloatAtomicExch(&mut self, val: ::core::ffi::c_uint) {
        unsafe {
            let val: u32 = ::std::mem::transmute(val);
            self._bitfield_1.set_const::<1usize, 1u8>(val as u64)
        }
    }
    #[inline]
    #[allow(unnecessary_transmutes)]
    pub unsafe fn hasGlobalFloatAtomicExch_raw(this: *const Self) -> ::core::ffi::c_uint {
        unsafe {
            ::std::mem::transmute(
                <__BindgenBitfieldUnit<[u8; 3usize]>>::raw_get_const::<1usize, 1u8>(
                    ::std::ptr::addr_of!((*this)._bitfield_1),
                ) as u32,
            )
        }
    }
    #[inline]
    #[allow(unnecessary_transmutes)]
    pub unsafe fn set_hasGlobalFloatAtomicExch_raw(this: *mut Self, val: ::core::ffi::c_uint) {
        unsafe {
            let val: u32 = ::std::mem::transmute(val);
            <__BindgenBitfieldUnit<[u8; 3usize]>>::raw_set_const::<1usize, 1u8>(
                ::std::ptr::addr_of_mut!((*this)._bitfield_1),
                val as u64,
            )
        }
    }
    #[inline]
    #[allow(unnecessary_transmutes)]
    pub fn hasSharedInt32Atomics(&self) -> ::core::ffi::c_uint {
        unsafe { ::std::mem::transmute(self._bitfield_1.get_const::<2usize, 1u8>() as u32) }
    }
    #[inline]
    #[allow(unnecessary_transmutes)]
    pub fn set_hasSharedInt32Atomics(&mut self, val: ::core::ffi::c_uint) {
        unsafe {
            let val: u32 = ::std::mem::transmute(val);
            self._bitfield_1.set_const::<2usize, 1u8>(val as u64)
        }
    }
    #[inline]
    #[allow(unnecessary_transmutes)]
    pub unsafe fn hasSharedInt32Atomics_raw(this: *const Self) -> ::core::ffi::c_uint {
        unsafe {
            ::std::mem::transmute(
                <__BindgenBitfieldUnit<[u8; 3usize]>>::raw_get_const::<2usize, 1u8>(
                    ::std::ptr::addr_of!((*this)._bitfield_1),
                ) as u32,
            )
        }
    }
    #[inline]
    #[allow(unnecessary_transmutes)]
    pub unsafe fn set_hasSharedInt32Atomics_raw(this: *mut Self, val: ::core::ffi::c_uint) {
        unsafe {
            let val: u32 = ::std::mem::transmute(val);
            <__BindgenBitfieldUnit<[u8; 3usize]>>::raw_set_const::<2usize, 1u8>(
                ::std::ptr::addr_of_mut!((*this)._bitfield_1),
                val as u64,
            )
        }
    }
    #[inline]
    #[allow(unnecessary_transmutes)]
    pub fn hasSharedFloatAtomicExch(&self) -> ::core::ffi::c_uint {
        unsafe { ::std::mem::transmute(self._bitfield_1.get_const::<3usize, 1u8>() as u32) }
    }
    #[inline]
    #[allow(unnecessary_transmutes)]
    pub fn set_hasSharedFloatAtomicExch(&mut self, val: ::core::ffi::c_uint) {
        unsafe {
            let val: u32 = ::std::mem::transmute(val);
            self._bitfield_1.set_const::<3usize, 1u8>(val as u64)
        }
    }
    #[inline]
    #[allow(unnecessary_transmutes)]
    pub unsafe fn hasSharedFloatAtomicExch_raw(this: *const Self) -> ::core::ffi::c_uint {
        unsafe {
            ::std::mem::transmute(
                <__BindgenBitfieldUnit<[u8; 3usize]>>::raw_get_const::<3usize, 1u8>(
                    ::std::ptr::addr_of!((*this)._bitfield_1),
                ) as u32,
            )
        }
    }
    #[inline]
    #[allow(unnecessary_transmutes)]
    pub unsafe fn set_hasSharedFloatAtomicExch_raw(this: *mut Self, val: ::core::ffi::c_uint) {
        unsafe {
            let val: u32 = ::std::mem::transmute(val);
            <__BindgenBitfieldUnit<[u8; 3usize]>>::raw_set_const::<3usize, 1u8>(
                ::std::ptr::addr_of_mut!((*this)._bitfield_1),
                val as u64,
            )
        }
    }
    #[inline]
    #[allow(unnecessary_transmutes)]
    pub fn hasFloatAtomicAdd(&self) -> ::core::ffi::c_uint {
        unsafe { ::std::mem::transmute(self._bitfield_1.get_const::<4usize, 1u8>() as u32) }
    }
    #[inline]
    #[allow(unnecessary_transmutes)]
    pub fn set_hasFloatAtomicAdd(&mut self, val: ::core::ffi::c_uint) {
        unsafe {
            let val: u32 = ::std::mem::transmute(val);
            self._bitfield_1.set_const::<4usize, 1u8>(val as u64)
        }
    }
    #[inline]
    #[allow(unnecessary_transmutes)]
    pub unsafe fn hasFloatAtomicAdd_raw(this: *const Self) -> ::core::ffi::c_uint {
        unsafe {
            ::std::mem::transmute(
                <__BindgenBitfieldUnit<[u8; 3usize]>>::raw_get_const::<4usize, 1u8>(
                    ::std::ptr::addr_of!((*this)._bitfield_1),
                ) as u32,
            )
        }
    }
    #[inline]
    #[allow(unnecessary_transmutes)]
    pub unsafe fn set_hasFloatAtomicAdd_raw(this: *mut Self, val: ::core::ffi::c_uint) {
        unsafe {
            let val: u32 = ::std::mem::transmute(val);
            <__BindgenBitfieldUnit<[u8; 3usize]>>::raw_set_const::<4usize, 1u8>(
                ::std::ptr::addr_of_mut!((*this)._bitfield_1),
                val as u64,
            )
        }
    }
    #[inline]
    #[allow(unnecessary_transmutes)]
    pub fn hasGlobalInt64Atomics(&self) -> ::core::ffi::c_uint {
        unsafe { ::std::mem::transmute(self._bitfield_1.get_const::<5usize, 1u8>() as u32) }
    }
    #[inline]
    #[allow(unnecessary_transmutes)]
    pub fn set_hasGlobalInt64Atomics(&mut self, val: ::core::ffi::c_uint) {
        unsafe {
            let val: u32 = ::std::mem::transmute(val);
            self._bitfield_1.set_const::<5usize, 1u8>(val as u64)
        }
    }
    #[inline]
    #[allow(unnecessary_transmutes)]
    pub unsafe fn hasGlobalInt64Atomics_raw(this: *const Self) -> ::core::ffi::c_uint {
        unsafe {
            ::std::mem::transmute(
                <__BindgenBitfieldUnit<[u8; 3usize]>>::raw_get_const::<5usize, 1u8>(
                    ::std::ptr::addr_of!((*this)._bitfield_1),
                ) as u32,
            )
        }
    }
    #[inline]
    #[allow(unnecessary_transmutes)]
    pub unsafe fn set_hasGlobalInt64Atomics_raw(this: *mut Self, val: ::core::ffi::c_uint) {
        unsafe {
            let val: u32 = ::std::mem::transmute(val);
            <__BindgenBitfieldUnit<[u8; 3usize]>>::raw_set_const::<5usize, 1u8>(
                ::std::ptr::addr_of_mut!((*this)._bitfield_1),
                val as u64,
            )
        }
    }
    #[inline]
    #[allow(unnecessary_transmutes)]
    pub fn hasSharedInt64Atomics(&self) -> ::core::ffi::c_uint {
        unsafe { ::std::mem::transmute(self._bitfield_1.get_const::<6usize, 1u8>() as u32) }
    }
    #[inline]
    #[allow(unnecessary_transmutes)]
    pub fn set_hasSharedInt64Atomics(&mut self, val: ::core::ffi::c_uint) {
        unsafe {
            let val: u32 = ::std::mem::transmute(val);
            self._bitfield_1.set_const::<6usize, 1u8>(val as u64)
        }
    }
    #[inline]
    #[allow(unnecessary_transmutes)]
    pub unsafe fn hasSharedInt64Atomics_raw(this: *const Self) -> ::core::ffi::c_uint {
        unsafe {
            ::std::mem::transmute(
                <__BindgenBitfieldUnit<[u8; 3usize]>>::raw_get_const::<6usize, 1u8>(
                    ::std::ptr::addr_of!((*this)._bitfield_1),
                ) as u32,
            )
        }
    }
    #[inline]
    #[allow(unnecessary_transmutes)]
    pub unsafe fn set_hasSharedInt64Atomics_raw(this: *mut Self, val: ::core::ffi::c_uint) {
        unsafe {
            let val: u32 = ::std::mem::transmute(val);
            <__BindgenBitfieldUnit<[u8; 3usize]>>::raw_set_const::<6usize, 1u8>(
                ::std::ptr::addr_of_mut!((*this)._bitfield_1),
                val as u64,
            )
        }
    }
    #[inline]
    #[allow(unnecessary_transmutes)]
    pub fn hasDoubles(&self) -> ::core::ffi::c_uint {
        unsafe { ::std::mem::transmute(self._bitfield_1.get_const::<7usize, 1u8>() as u32) }
    }
    #[inline]
    #[allow(unnecessary_transmutes)]
    pub fn set_hasDoubles(&mut self, val: ::core::ffi::c_uint) {
        unsafe {
            let val: u32 = ::std::mem::transmute(val);
            self._bitfield_1.set_const::<7usize, 1u8>(val as u64)
        }
    }
    #[inline]
    #[allow(unnecessary_transmutes)]
    pub unsafe fn hasDoubles_raw(this: *const Self) -> ::core::ffi::c_uint {
        unsafe {
            ::std::mem::transmute(
                <__BindgenBitfieldUnit<[u8; 3usize]>>::raw_get_const::<7usize, 1u8>(
                    ::std::ptr::addr_of!((*this)._bitfield_1),
                ) as u32,
            )
        }
    }
    #[inline]
    #[allow(unnecessary_transmutes)]
    pub unsafe fn set_hasDoubles_raw(this: *mut Self, val: ::core::ffi::c_uint) {
        unsafe {
            let val: u32 = ::std::mem::transmute(val);
            <__BindgenBitfieldUnit<[u8; 3usize]>>::raw_set_const::<7usize, 1u8>(
                ::std::ptr::addr_of_mut!((*this)._bitfield_1),
                val as u64,
            )
        }
    }
    #[inline]
    #[allow(unnecessary_transmutes)]
    pub fn hasWarpVote(&self) -> ::core::ffi::c_uint {
        unsafe { ::std::mem::transmute(self._bitfield_1.get_const::<8usize, 1u8>() as u32) }
    }
    #[inline]
    #[allow(unnecessary_transmutes)]
    pub fn set_hasWarpVote(&mut self, val: ::core::ffi::c_uint) {
        unsafe {
            let val: u32 = ::std::mem::transmute(val);
            self._bitfield_1.set_const::<8usize, 1u8>(val as u64)
        }
    }
    #[inline]
    #[allow(unnecessary_transmutes)]
    pub unsafe fn hasWarpVote_raw(this: *const Self) -> ::core::ffi::c_uint {
        unsafe {
            ::std::mem::transmute(
                <__BindgenBitfieldUnit<[u8; 3usize]>>::raw_get_const::<8usize, 1u8>(
                    ::std::ptr::addr_of!((*this)._bitfield_1),
                ) as u32,
            )
        }
    }
    #[inline]
    #[allow(unnecessary_transmutes)]
    pub unsafe fn set_hasWarpVote_raw(this: *mut Self, val: ::core::ffi::c_uint) {
        unsafe {
            let val: u32 = ::std::mem::transmute(val);
            <__BindgenBitfieldUnit<[u8; 3usize]>>::raw_set_const::<8usize, 1u8>(
                ::std::ptr::addr_of_mut!((*this)._bitfield_1),
                val as u64,
            )
        }
    }
    #[inline]
    #[allow(unnecessary_transmutes)]
    pub fn hasWarpBallot(&self) -> ::core::ffi::c_uint {
        unsafe { ::std::mem::transmute(self._bitfield_1.get_const::<9usize, 1u8>() as u32) }
    }
    #[inline]
    #[allow(unnecessary_transmutes)]
    pub fn set_hasWarpBallot(&mut self, val: ::core::ffi::c_uint) {
        unsafe {
            let val: u32 = ::std::mem::transmute(val);
            self._bitfield_1.set_const::<9usize, 1u8>(val as u64)
        }
    }
    #[inline]
    #[allow(unnecessary_transmutes)]
    pub unsafe fn hasWarpBallot_raw(this: *const Self) -> ::core::ffi::c_uint {
        unsafe {
            ::std::mem::transmute(
                <__BindgenBitfieldUnit<[u8; 3usize]>>::raw_get_const::<9usize, 1u8>(
                    ::std::ptr::addr_of!((*this)._bitfield_1),
                ) as u32,
            )
        }
    }
    #[inline]
    #[allow(unnecessary_transmutes)]
    pub unsafe fn set_hasWarpBallot_raw(this: *mut Self, val: ::core::ffi::c_uint) {
        unsafe {
            let val: u32 = ::std::mem::transmute(val);
            <__BindgenBitfieldUnit<[u8; 3usize]>>::raw_set_const::<9usize, 1u8>(
                ::std::ptr::addr_of_mut!((*this)._bitfield_1),
                val as u64,
            )
        }
    }
    #[inline]
    #[allow(unnecessary_transmutes)]
    pub fn hasWarpShuffle(&self) -> ::core::ffi::c_uint {
        unsafe { ::std::mem::transmute(self._bitfield_1.get_const::<10usize, 1u8>() as u32) }
    }
    #[inline]
    #[allow(unnecessary_transmutes)]
    pub fn set_hasWarpShuffle(&mut self, val: ::core::ffi::c_uint) {
        unsafe {
            let val: u32 = ::std::mem::transmute(val);
            self._bitfield_1.set_const::<10usize, 1u8>(val as u64)
        }
    }
    #[inline]
    #[allow(unnecessary_transmutes)]
    pub unsafe fn hasWarpShuffle_raw(this: *const Self) -> ::core::ffi::c_uint {
        unsafe {
            ::std::mem::transmute(
                <__BindgenBitfieldUnit<[u8; 3usize]>>::raw_get_const::<10usize, 1u8>(
                    ::std::ptr::addr_of!((*this)._bitfield_1),
                ) as u32,
            )
        }
    }
    #[inline]
    #[allow(unnecessary_transmutes)]
    pub unsafe fn set_hasWarpShuffle_raw(this: *mut Self, val: ::core::ffi::c_uint) {
        unsafe {
            let val: u32 = ::std::mem::transmute(val);
            <__BindgenBitfieldUnit<[u8; 3usize]>>::raw_set_const::<10usize, 1u8>(
                ::std::ptr::addr_of_mut!((*this)._bitfield_1),
                val as u64,
            )
        }
    }
    #[inline]
    #[allow(unnecessary_transmutes)]
    pub fn hasFunnelShift(&self) -> ::core::ffi::c_uint {
        unsafe { ::std::mem::transmute(self._bitfield_1.get_const::<11usize, 1u8>() as u32) }
    }
    #[inline]
    #[allow(unnecessary_transmutes)]
    pub fn set_hasFunnelShift(&mut self, val: ::core::ffi::c_uint) {
        unsafe {
            let val: u32 = ::std::mem::transmute(val);
            self._bitfield_1.set_const::<11usize, 1u8>(val as u64)
        }
    }
    #[inline]
    #[allow(unnecessary_transmutes)]
    pub unsafe fn hasFunnelShift_raw(this: *const Self) -> ::core::ffi::c_uint {
        unsafe {
            ::std::mem::transmute(
                <__BindgenBitfieldUnit<[u8; 3usize]>>::raw_get_const::<11usize, 1u8>(
                    ::std::ptr::addr_of!((*this)._bitfield_1),
                ) as u32,
            )
        }
    }
    #[inline]
    #[allow(unnecessary_transmutes)]
    pub unsafe fn set_hasFunnelShift_raw(this: *mut Self, val: ::core::ffi::c_uint) {
        unsafe {
            let val: u32 = ::std::mem::transmute(val);
            <__BindgenBitfieldUnit<[u8; 3usize]>>::raw_set_const::<11usize, 1u8>(
                ::std::ptr::addr_of_mut!((*this)._bitfield_1),
                val as u64,
            )
        }
    }
    #[inline]
    #[allow(unnecessary_transmutes)]
    pub fn hasThreadFenceSystem(&self) -> ::core::ffi::c_uint {
        unsafe { ::std::mem::transmute(self._bitfield_1.get_const::<12usize, 1u8>() as u32) }
    }
    #[inline]
    #[allow(unnecessary_transmutes)]
    pub fn set_hasThreadFenceSystem(&mut self, val: ::core::ffi::c_uint) {
        unsafe {
            let val: u32 = ::std::mem::transmute(val);
            self._bitfield_1.set_const::<12usize, 1u8>(val as u64)
        }
    }
    #[inline]
    #[allow(unnecessary_transmutes)]
    pub unsafe fn hasThreadFenceSystem_raw(this: *const Self) -> ::core::ffi::c_uint {
        unsafe {
            ::std::mem::transmute(
                <__BindgenBitfieldUnit<[u8; 3usize]>>::raw_get_const::<12usize, 1u8>(
                    ::std::ptr::addr_of!((*this)._bitfield_1),
                ) as u32,
            )
        }
    }
    #[inline]
    #[allow(unnecessary_transmutes)]
    pub unsafe fn set_hasThreadFenceSystem_raw(this: *mut Self, val: ::core::ffi::c_uint) {
        unsafe {
            let val: u32 = ::std::mem::transmute(val);
            <__BindgenBitfieldUnit<[u8; 3usize]>>::raw_set_const::<12usize, 1u8>(
                ::std::ptr::addr_of_mut!((*this)._bitfield_1),
                val as u64,
            )
        }
    }
    #[inline]
    #[allow(unnecessary_transmutes)]
    pub fn hasSyncThreadsExt(&self) -> ::core::ffi::c_uint {
        unsafe { ::std::mem::transmute(self._bitfield_1.get_const::<13usize, 1u8>() as u32) }
    }
    #[inline]
    #[allow(unnecessary_transmutes)]
    pub fn set_hasSyncThreadsExt(&mut self, val: ::core::ffi::c_uint) {
        unsafe {
            let val: u32 = ::std::mem::transmute(val);
            self._bitfield_1.set_const::<13usize, 1u8>(val as u64)
        }
    }
    #[inline]
    #[allow(unnecessary_transmutes)]
    pub unsafe fn hasSyncThreadsExt_raw(this: *const Self) -> ::core::ffi::c_uint {
        unsafe {
            ::std::mem::transmute(
                <__BindgenBitfieldUnit<[u8; 3usize]>>::raw_get_const::<13usize, 1u8>(
                    ::std::ptr::addr_of!((*this)._bitfield_1),
                ) as u32,
            )
        }
    }
    #[inline]
    #[allow(unnecessary_transmutes)]
    pub unsafe fn set_hasSyncThreadsExt_raw(this: *mut Self, val: ::core::ffi::c_uint) {
        unsafe {
            let val: u32 = ::std::mem::transmute(val);
            <__BindgenBitfieldUnit<[u8; 3usize]>>::raw_set_const::<13usize, 1u8>(
                ::std::ptr::addr_of_mut!((*this)._bitfield_1),
                val as u64,
            )
        }
    }
    #[inline]
    #[allow(unnecessary_transmutes)]
    pub fn hasSurfaceFuncs(&self) -> ::core::ffi::c_uint {
        unsafe { ::std::mem::transmute(self._bitfield_1.get_const::<14usize, 1u8>() as u32) }
    }
    #[inline]
    #[allow(unnecessary_transmutes)]
    pub fn set_hasSurfaceFuncs(&mut self, val: ::core::ffi::c_uint) {
        unsafe {
            let val: u32 = ::std::mem::transmute(val);
            self._bitfield_1.set_const::<14usize, 1u8>(val as u64)
        }
    }
    #[inline]
    #[allow(unnecessary_transmutes)]
    pub unsafe fn hasSurfaceFuncs_raw(this: *const Self) -> ::core::ffi::c_uint {
        unsafe {
            ::std::mem::transmute(
                <__BindgenBitfieldUnit<[u8; 3usize]>>::raw_get_const::<14usize, 1u8>(
                    ::std::ptr::addr_of!((*this)._bitfield_1),
                ) as u32,
            )
        }
    }
    #[inline]
    #[allow(unnecessary_transmutes)]
    pub unsafe fn set_hasSurfaceFuncs_raw(this: *mut Self, val: ::core::ffi::c_uint) {
        unsafe {
            let val: u32 = ::std::mem::transmute(val);
            <__BindgenBitfieldUnit<[u8; 3usize]>>::raw_set_const::<14usize, 1u8>(
                ::std::ptr::addr_of_mut!((*this)._bitfield_1),
                val as u64,
            )
        }
    }
    #[inline]
    #[allow(unnecessary_transmutes)]
    pub fn has3dGrid(&self) -> ::core::ffi::c_uint {
        unsafe { ::std::mem::transmute(self._bitfield_1.get_const::<15usize, 1u8>() as u32) }
    }
    #[inline]
    #[allow(unnecessary_transmutes)]
    pub fn set_has3dGrid(&mut self, val: ::core::ffi::c_uint) {
        unsafe {
            let val: u32 = ::std::mem::transmute(val);
            self._bitfield_1.set_const::<15usize, 1u8>(val as u64)
        }
    }
    #[inline]
    #[allow(unnecessary_transmutes)]
    pub unsafe fn has3dGrid_raw(this: *const Self) -> ::core::ffi::c_uint {
        unsafe {
            ::std::mem::transmute(
                <__BindgenBitfieldUnit<[u8; 3usize]>>::raw_get_const::<15usize, 1u8>(
                    ::std::ptr::addr_of!((*this)._bitfield_1),
                ) as u32,
            )
        }
    }
    #[inline]
    #[allow(unnecessary_transmutes)]
    pub unsafe fn set_has3dGrid_raw(this: *mut Self, val: ::core::ffi::c_uint) {
        unsafe {
            let val: u32 = ::std::mem::transmute(val);
            <__BindgenBitfieldUnit<[u8; 3usize]>>::raw_set_const::<15usize, 1u8>(
                ::std::ptr::addr_of_mut!((*this)._bitfield_1),
                val as u64,
            )
        }
    }
    #[inline]
    #[allow(unnecessary_transmutes)]
    pub fn hasDynamicParallelism(&self) -> ::core::ffi::c_uint {
        unsafe { ::std::mem::transmute(self._bitfield_1.get_const::<16usize, 1u8>() as u32) }
    }
    #[inline]
    #[allow(unnecessary_transmutes)]
    pub fn set_hasDynamicParallelism(&mut self, val: ::core::ffi::c_uint) {
        unsafe {
            let val: u32 = ::std::mem::transmute(val);
            self._bitfield_1.set_const::<16usize, 1u8>(val as u64)
        }
    }
    #[inline]
    #[allow(unnecessary_transmutes)]
    pub unsafe fn hasDynamicParallelism_raw(this: *const Self) -> ::core::ffi::c_uint {
        unsafe {
            ::std::mem::transmute(
                <__BindgenBitfieldUnit<[u8; 3usize]>>::raw_get_const::<16usize, 1u8>(
                    ::std::ptr::addr_of!((*this)._bitfield_1),
                ) as u32,
            )
        }
    }
    #[inline]
    #[allow(unnecessary_transmutes)]
    pub unsafe fn set_hasDynamicParallelism_raw(this: *mut Self, val: ::core::ffi::c_uint) {
        unsafe {
            let val: u32 = ::std::mem::transmute(val);
            <__BindgenBitfieldUnit<[u8; 3usize]>>::raw_set_const::<16usize, 1u8>(
                ::std::ptr::addr_of_mut!((*this)._bitfield_1),
                val as u64,
            )
        }
    }
    #[inline]
    #[allow(unnecessary_transmutes)]
    pub fn new_bitfield_1(
        hasGlobalInt32Atomics: ::core::ffi::c_uint,
        hasGlobalFloatAtomicExch: ::core::ffi::c_uint,
        hasSharedInt32Atomics: ::core::ffi::c_uint,
        hasSharedFloatAtomicExch: ::core::ffi::c_uint,
        hasFloatAtomicAdd: ::core::ffi::c_uint,
        hasGlobalInt64Atomics: ::core::ffi::c_uint,
        hasSharedInt64Atomics: ::core::ffi::c_uint,
        hasDoubles: ::core::ffi::c_uint,
        hasWarpVote: ::core::ffi::c_uint,
        hasWarpBallot: ::core::ffi::c_uint,
        hasWarpShuffle: ::core::ffi::c_uint,
        hasFunnelShift: ::core::ffi::c_uint,
        hasThreadFenceSystem: ::core::ffi::c_uint,
        hasSyncThreadsExt: ::core::ffi::c_uint,
        hasSurfaceFuncs: ::core::ffi::c_uint,
        has3dGrid: ::core::ffi::c_uint,
        hasDynamicParallelism: ::core::ffi::c_uint,
    ) -> __BindgenBitfieldUnit<[u8; 3usize]> {
        let mut __bindgen_bitfield_unit: __BindgenBitfieldUnit<[u8; 3usize]> = Default::default();
        __bindgen_bitfield_unit.set_const::<0usize, 1u8>({
            let hasGlobalInt32Atomics: u32 =
                unsafe { ::std::mem::transmute(hasGlobalInt32Atomics) };
            hasGlobalInt32Atomics as u64
        });
        __bindgen_bitfield_unit.set_const::<1usize, 1u8>({
            let hasGlobalFloatAtomicExch: u32 =
                unsafe { ::std::mem::transmute(hasGlobalFloatAtomicExch) };
            hasGlobalFloatAtomicExch as u64
        });
        __bindgen_bitfield_unit.set_const::<2usize, 1u8>({
            let hasSharedInt32Atomics: u32 =
                unsafe { ::std::mem::transmute(hasSharedInt32Atomics) };
            hasSharedInt32Atomics as u64
        });
        __bindgen_bitfield_unit.set_const::<3usize, 1u8>({
            let hasSharedFloatAtomicExch: u32 =
                unsafe { ::std::mem::transmute(hasSharedFloatAtomicExch) };
            hasSharedFloatAtomicExch as u64
        });
        __bindgen_bitfield_unit.set_const::<4usize, 1u8>({
            let hasFloatAtomicAdd: u32 = unsafe { ::std::mem::transmute(hasFloatAtomicAdd) };
            hasFloatAtomicAdd as u64
        });
        __bindgen_bitfield_unit.set_const::<5usize, 1u8>({
            let hasGlobalInt64Atomics: u32 =
                unsafe { ::std::mem::transmute(hasGlobalInt64Atomics) };
            hasGlobalInt64Atomics as u64
        });
        __bindgen_bitfield_unit.set_const::<6usize, 1u8>({
            let hasSharedInt64Atomics: u32 =
                unsafe { ::std::mem::transmute(hasSharedInt64Atomics) };
            hasSharedInt64Atomics as u64
        });
        __bindgen_bitfield_unit.set_const::<7usize, 1u8>({
            let hasDoubles: u32 = unsafe { ::std::mem::transmute(hasDoubles) };
            hasDoubles as u64
        });
        __bindgen_bitfield_unit.set_const::<8usize, 1u8>({
            let hasWarpVote: u32 = unsafe { ::std::mem::transmute(hasWarpVote) };
            hasWarpVote as u64
        });
        __bindgen_bitfield_unit.set_const::<9usize, 1u8>({
            let hasWarpBallot: u32 = unsafe { ::std::mem::transmute(hasWarpBallot) };
            hasWarpBallot as u64
        });
        __bindgen_bitfield_unit.set_const::<10usize, 1u8>({
            let hasWarpShuffle: u32 = unsafe { ::std::mem::transmute(hasWarpShuffle) };
            hasWarpShuffle as u64
        });
        __bindgen_bitfield_unit.set_const::<11usize, 1u8>({
            let hasFunnelShift: u32 = unsafe { ::std::mem::transmute(hasFunnelShift) };
            hasFunnelShift as u64
        });
        __bindgen_bitfield_unit.set_const::<12usize, 1u8>({
            let hasThreadFenceSystem: u32 = unsafe { ::std::mem::transmute(hasThreadFenceSystem) };
            hasThreadFenceSystem as u64
        });
        __bindgen_bitfield_unit.set_const::<13usize, 1u8>({
            let hasSyncThreadsExt: u32 = unsafe { ::std::mem::transmute(hasSyncThreadsExt) };
            hasSyncThreadsExt as u64
        });
        __bindgen_bitfield_unit.set_const::<14usize, 1u8>({
            let hasSurfaceFuncs: u32 = unsafe { ::std::mem::transmute(hasSurfaceFuncs) };
            hasSurfaceFuncs as u64
        });
        __bindgen_bitfield_unit.set_const::<15usize, 1u8>({
            let has3dGrid: u32 = unsafe { ::std::mem::transmute(has3dGrid) };
            has3dGrid as u64
        });
        __bindgen_bitfield_unit.set_const::<16usize, 1u8>({
            let hasDynamicParallelism: u32 =
                unsafe { ::std::mem::transmute(hasDynamicParallelism) };
            hasDynamicParallelism as u64
        });
        __bindgen_bitfield_unit
    }
}
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct hipUUID_t {
    pub bytes: [::core::ffi::c_char; 16usize],
}
pub type hipUUID = hipUUID_t;
impl hipError_t {
    /// Successful completion.
    pub const hipSuccess: hipError_t = hipError_t(0);
    /// One or more of the parameters passed to the API call is NULL
    /// or not in an acceptable range.
    pub const hipErrorInvalidValue: hipError_t = hipError_t(1);
    /// out of memory range.
    pub const hipErrorOutOfMemory: hipError_t = hipError_t(2);
    /// Memory allocation error.
    pub const hipErrorMemoryAllocation: hipError_t = hipError_t(2);
    /// Invalid not initialized
    pub const hipErrorNotInitialized: hipError_t = hipError_t(3);
    pub const hipErrorInitializationError: hipError_t = hipError_t(3);
    /// Deinitialized
    pub const hipErrorDeinitialized: hipError_t = hipError_t(4);
    pub const hipErrorProfilerDisabled: hipError_t = hipError_t(5);
    pub const hipErrorProfilerNotInitialized: hipError_t = hipError_t(6);
    pub const hipErrorProfilerAlreadyStarted: hipError_t = hipError_t(7);
    pub const hipErrorProfilerAlreadyStopped: hipError_t = hipError_t(8);
    /// Invalide configuration
    pub const hipErrorInvalidConfiguration: hipError_t = hipError_t(9);
    /// Invalid pitch value
    pub const hipErrorInvalidPitchValue: hipError_t = hipError_t(12);
    /// Invalid symbol
    pub const hipErrorInvalidSymbol: hipError_t = hipError_t(13);
    /// Invalid Device Pointer
    pub const hipErrorInvalidDevicePointer: hipError_t = hipError_t(17);
    /// Invalid memory copy direction
    pub const hipErrorInvalidMemcpyDirection: hipError_t = hipError_t(21);
    pub const hipErrorInsufficientDriver: hipError_t = hipError_t(35);
    pub const hipErrorMissingConfiguration: hipError_t = hipError_t(52);
    pub const hipErrorPriorLaunchFailure: hipError_t = hipError_t(53);
    /// Invalid device function
    pub const hipErrorInvalidDeviceFunction: hipError_t = hipError_t(98);
    /// Call to hipGetDeviceCount returned 0 devices
    pub const hipErrorNoDevice: hipError_t = hipError_t(100);
    /// DeviceID must be in range from 0 to compute-devices.
    pub const hipErrorInvalidDevice: hipError_t = hipError_t(101);
    /// Invalid image
    pub const hipErrorInvalidImage: hipError_t = hipError_t(200);
    /// Produced when input context is invalid.
    pub const hipErrorInvalidContext: hipError_t = hipError_t(201);
    pub const hipErrorContextAlreadyCurrent: hipError_t = hipError_t(202);
    pub const hipErrorMapFailed: hipError_t = hipError_t(205);
    /// Produced when the IPC memory attach failed from ROCr.
    pub const hipErrorMapBufferObjectFailed: hipError_t = hipError_t(205);
    pub const hipErrorUnmapFailed: hipError_t = hipError_t(206);
    pub const hipErrorArrayIsMapped: hipError_t = hipError_t(207);
    pub const hipErrorAlreadyMapped: hipError_t = hipError_t(208);
    pub const hipErrorNoBinaryForGpu: hipError_t = hipError_t(209);
    pub const hipErrorAlreadyAcquired: hipError_t = hipError_t(210);
    pub const hipErrorNotMapped: hipError_t = hipError_t(211);
    pub const hipErrorNotMappedAsArray: hipError_t = hipError_t(212);
    pub const hipErrorNotMappedAsPointer: hipError_t = hipError_t(213);
    pub const hipErrorECCNotCorrectable: hipError_t = hipError_t(214);
    /// Unsupported limit
    pub const hipErrorUnsupportedLimit: hipError_t = hipError_t(215);
    /// The context is already in use
    pub const hipErrorContextAlreadyInUse: hipError_t = hipError_t(216);
    pub const hipErrorPeerAccessUnsupported: hipError_t = hipError_t(217);
    /// In CUDA DRV, it is CUDA_ERROR_INVALID_PTX
    pub const hipErrorInvalidKernelFile: hipError_t = hipError_t(218);
    pub const hipErrorInvalidGraphicsContext: hipError_t = hipError_t(219);
    /// Invalid source.
    pub const hipErrorInvalidSource: hipError_t = hipError_t(300);
    /// the file is not found.
    pub const hipErrorFileNotFound: hipError_t = hipError_t(301);
    pub const hipErrorSharedObjectSymbolNotFound: hipError_t = hipError_t(302);
    /// Failed to initialize shared object.
    pub const hipErrorSharedObjectInitFailed: hipError_t = hipError_t(303);
    /// Not the correct operating system
    pub const hipErrorOperatingSystem: hipError_t = hipError_t(304);
    /// Invalide handle
    pub const hipErrorInvalidHandle: hipError_t = hipError_t(400);
    /// Resource handle (hipEvent_t or hipStream_t) invalid.
    pub const hipErrorInvalidResourceHandle: hipError_t = hipError_t(400);
    /// Resource required is not in a valid state to perform operation.
    pub const hipErrorIllegalState: hipError_t = hipError_t(401);
    /// Not found
    pub const hipErrorNotFound: hipError_t = hipError_t(500);
    /// Indicates that asynchronous operations enqueued earlier are not
    /// ready.  This is not actually an error, but is used to distinguish
    /// from hipSuccess (which indicates completion).  APIs that return
    /// this error include hipEventQuery and hipStreamQuery.
    pub const hipErrorNotReady: hipError_t = hipError_t(600);
    pub const hipErrorIllegalAddress: hipError_t = hipError_t(700);
    /// Out of resources error.
    pub const hipErrorLaunchOutOfResources: hipError_t = hipError_t(701);
    /// Timeout for the launch.
    pub const hipErrorLaunchTimeOut: hipError_t = hipError_t(702);
    /// Peer access was already enabled from the current
    /// device.
    pub const hipErrorPeerAccessAlreadyEnabled: hipError_t = hipError_t(704);
    /// Peer access was never enabled from the current device.
    pub const hipErrorPeerAccessNotEnabled: hipError_t = hipError_t(705);
    /// The process is active.
    pub const hipErrorSetOnActiveProcess: hipError_t = hipError_t(708);
    /// The context is already destroyed
    pub const hipErrorContextIsDestroyed: hipError_t = hipError_t(709);
    /// Produced when the kernel calls assert.
    pub const hipErrorAssert: hipError_t = hipError_t(710);
    /// Produced when trying to lock a page-locked
    /// memory.
    pub const hipErrorHostMemoryAlreadyRegistered: hipError_t = hipError_t(712);
    /// Produced when trying to unlock a non-page-locked
    /// memory.
    pub const hipErrorHostMemoryNotRegistered: hipError_t = hipError_t(713);
    /// An exception occurred on the device while executing a kernel.
    pub const hipErrorLaunchFailure: hipError_t = hipError_t(719);
    /// This error indicates that the number of blocks
    /// launched per grid for a kernel that was launched
    /// via cooperative launch APIs exceeds the maximum
    /// number of allowed blocks for the current device.
    pub const hipErrorCooperativeLaunchTooLarge: hipError_t = hipError_t(720);
    /// The attempted operation is not permitted, typically because the
    /// resource is owned by another object that is responsible for
    /// releasing it.
    pub const hipErrorNotPermitted: hipError_t = hipError_t(800);
    /// Produced when the hip API is not supported/implemented
    pub const hipErrorNotSupported: hipError_t = hipError_t(801);
    /// The operation is not permitted when the stream
    /// is capturing.
    pub const hipErrorStreamCaptureUnsupported: hipError_t = hipError_t(900);
    /// The current capture sequence on the stream
    /// has been invalidated due to a previous error.
    pub const hipErrorStreamCaptureInvalidated: hipError_t = hipError_t(901);
    /// The operation would have resulted in a merge of
    /// two independent capture sequences.
    pub const hipErrorStreamCaptureMerge: hipError_t = hipError_t(902);
    /// The capture was not initiated in this stream.
    pub const hipErrorStreamCaptureUnmatched: hipError_t = hipError_t(903);
    /// The capture sequence contains a fork that was not
    /// joined to the primary stream.
    pub const hipErrorStreamCaptureUnjoined: hipError_t = hipError_t(904);
    /// A dependency would have been created which crosses
    /// the capture sequence boundary. Only implicit
    /// in-stream ordering dependencies  are allowed
    /// to cross the boundary
    pub const hipErrorStreamCaptureIsolation: hipError_t = hipError_t(905);
    /// The operation would have resulted in a disallowed
    /// implicit dependency on a current capture sequence
    /// from hipStreamLegacy.
    pub const hipErrorStreamCaptureImplicit: hipError_t = hipError_t(906);
    /// The operation is not permitted on an event which was last
    /// recorded in a capturing stream.
    pub const hipErrorCapturedEvent: hipError_t = hipError_t(907);
    /// A stream capture sequence not initiated with
    /// the hipStreamCaptureModeRelaxed argument to
    /// hipStreamBeginCapture was passed to
    /// hipStreamEndCapture in a different thread.
    pub const hipErrorStreamCaptureWrongThread: hipError_t = hipError_t(908);
    /// This error indicates that the graph update
    /// not performed because it included changes which
    /// violated constraintsspecific to instantiated graph
    /// update.
    pub const hipErrorGraphExecUpdateFailure: hipError_t = hipError_t(910);
    /// Invalid channel descriptor.
    pub const hipErrorInvalidChannelDescriptor: hipError_t = hipError_t(911);
    /// Invalid texture.
    pub const hipErrorInvalidTexture: hipError_t = hipError_t(912);
    /// Resource type is not valid for the operation.
    pub const hipErrorInvalidResourceType: hipError_t = hipError_t(914);
    /// Resource configuration is not valid for
    /// the operation.
    pub const hipErrorInvalidResourceConfiguration: hipError_t = hipError_t(915);
    /// The stream is detached.
    pub const hipErrorStreamDetached: hipError_t = hipError_t(916);
    /// Unknown error.
    pub const hipErrorUnknown: hipError_t = hipError_t(999);
    /// HSA runtime memory call returned error.  Typically not seen
    /// in production systems.
    pub const hipErrorRuntimeMemory: hipError_t = hipError_t(1052);
    /// HSA runtime call other than memory returned error.  Typically
    /// not seen in production systems.
    pub const hipErrorRuntimeOther: hipError_t = hipError_t(1053);
    /// The specified cluster size is invalid, for instance
    /// when passing launch configurations to occupancy
    /// calculations
    pub const hipErrorInvalidClusterSize: hipError_t = hipError_t(1054);
    /// Marker that more error codes are needed.
    pub const hipErrorTbd: hipError_t = hipError_t(1055);
}
#[repr(transparent)]
/// HIP error type
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipError_t(u32);
impl hipMemoryType {
    /// Unregistered memory
    pub const hipMemoryTypeUnregistered: hipMemoryType = hipMemoryType(0);
    /// Memory is physically located on host
    pub const hipMemoryTypeHost: hipMemoryType = hipMemoryType(1);
    /// Memory is physically located on device. (see deviceId for
    /// specific device)
    pub const hipMemoryTypeDevice: hipMemoryType = hipMemoryType(2);
    /// Managed memory, automaticallly managed by the unified
    /// memory system
    /// place holder for new values.
    pub const hipMemoryTypeManaged: hipMemoryType = hipMemoryType(3);
    /// Array memory, physically located on device. (see deviceId for
    /// specific device)
    pub const hipMemoryTypeArray: hipMemoryType = hipMemoryType(10);
    /// unified address space
    pub const hipMemoryTypeUnified: hipMemoryType = hipMemoryType(11);
}
#[repr(transparent)]
/// hipMemoryType (for pointer attributes)
/// @note hipMemoryType enum values are combination of cudaMemoryType and cuMemoryType and AMD
/// specific enum values.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipMemoryType(pub ::core::ffi::c_int);
/// Pointer attributes
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct hipPointerAttribute_t {
    pub type_: hipMemoryType,
    pub device: ::core::ffi::c_int,
    pub devicePointer: *mut ::core::ffi::c_void,
    pub hostPointer: *mut ::core::ffi::c_void,
    pub isManaged: ::core::ffi::c_int,
    pub allocationFlags: ::core::ffi::c_uint,
}
impl hipDeviceAttribute_t {
    pub const hipDeviceAttributeCudaCompatibleBegin: hipDeviceAttribute_t = hipDeviceAttribute_t(0);
    pub const hipDeviceAttributeEccEnabled: hipDeviceAttribute_t = hipDeviceAttribute_t(0);
    /// Cuda only. The maximum size of the window
    /// policy in bytes.
    pub const hipDeviceAttributeAccessPolicyMaxWindowSize: hipDeviceAttribute_t =
        hipDeviceAttribute_t(1);
    /// Asynchronous engines number.
    pub const hipDeviceAttributeAsyncEngineCount: hipDeviceAttribute_t = hipDeviceAttribute_t(2);
    /// Whether host memory can be mapped into device address
    /// space
    pub const hipDeviceAttributeCanMapHostMemory: hipDeviceAttribute_t = hipDeviceAttribute_t(3);
    /// Device can access host registered
    /// memory at the same virtual address as
    /// the CPU
    pub const hipDeviceAttributeCanUseHostPointerForRegisteredMem: hipDeviceAttribute_t =
        hipDeviceAttribute_t(4);
    /// Peak clock frequency in kilohertz.
    pub const hipDeviceAttributeClockRate: hipDeviceAttribute_t = hipDeviceAttribute_t(5);
    /// Compute mode that device is currently in.
    pub const hipDeviceAttributeComputeMode: hipDeviceAttribute_t = hipDeviceAttribute_t(6);
    /// Device supports Compute Preemption.
    pub const hipDeviceAttributeComputePreemptionSupported: hipDeviceAttribute_t =
        hipDeviceAttribute_t(7);
    /// Device can possibly execute multiple kernels
    /// concurrently.
    pub const hipDeviceAttributeConcurrentKernels: hipDeviceAttribute_t = hipDeviceAttribute_t(8);
    /// Device can coherently access managed memory
    /// concurrently with the CPU
    pub const hipDeviceAttributeConcurrentManagedAccess: hipDeviceAttribute_t =
        hipDeviceAttribute_t(9);
    /// Support cooperative launch
    pub const hipDeviceAttributeCooperativeLaunch: hipDeviceAttribute_t = hipDeviceAttribute_t(10);
    /// Support cooperative launch on multiple
    /// devices
    pub const hipDeviceAttributeCooperativeMultiDeviceLaunch: hipDeviceAttribute_t =
        hipDeviceAttribute_t(11);
    /// Device can concurrently copy memory and execute a kernel.
    /// Deprecated. Use instead asyncEngineCount.
    pub const hipDeviceAttributeDeviceOverlap: hipDeviceAttribute_t = hipDeviceAttribute_t(12);
    /// Host can directly access managed memory on
    /// the device without migration
    pub const hipDeviceAttributeDirectManagedMemAccessFromHost: hipDeviceAttribute_t =
        hipDeviceAttribute_t(13);
    /// Device supports caching globals in L1
    pub const hipDeviceAttributeGlobalL1CacheSupported: hipDeviceAttribute_t =
        hipDeviceAttribute_t(14);
    /// Link between the device and the host supports
    /// native atomic operations
    pub const hipDeviceAttributeHostNativeAtomicSupported: hipDeviceAttribute_t =
        hipDeviceAttribute_t(15);
    /// Device is integrated GPU
    pub const hipDeviceAttributeIntegrated: hipDeviceAttribute_t = hipDeviceAttribute_t(16);
    /// Multiple GPU devices.
    pub const hipDeviceAttributeIsMultiGpuBoard: hipDeviceAttribute_t = hipDeviceAttribute_t(17);
    /// Run time limit for kernels executed on the device
    pub const hipDeviceAttributeKernelExecTimeout: hipDeviceAttribute_t = hipDeviceAttribute_t(18);
    /// Size of L2 cache in bytes. 0 if the device doesn't have L2
    /// cache.
    pub const hipDeviceAttributeL2CacheSize: hipDeviceAttribute_t = hipDeviceAttribute_t(19);
    /// caching locals in L1 is supported
    pub const hipDeviceAttributeLocalL1CacheSupported: hipDeviceAttribute_t =
        hipDeviceAttribute_t(20);
    /// 8-byte locally unique identifier in 8 bytes. Undefined on TCC and
    /// non-Windows platforms
    pub const hipDeviceAttributeLuid: hipDeviceAttribute_t = hipDeviceAttribute_t(21);
    /// Luid device node mask. Undefined on TCC and
    /// non-Windows platforms
    pub const hipDeviceAttributeLuidDeviceNodeMask: hipDeviceAttribute_t = hipDeviceAttribute_t(22);
    /// Major compute capability version number.
    pub const hipDeviceAttributeComputeCapabilityMajor: hipDeviceAttribute_t =
        hipDeviceAttribute_t(23);
    /// Device supports allocating managed memory on this system
    pub const hipDeviceAttributeManagedMemory: hipDeviceAttribute_t = hipDeviceAttribute_t(24);
    /// Max block size per multiprocessor
    pub const hipDeviceAttributeMaxBlocksPerMultiProcessor: hipDeviceAttribute_t =
        hipDeviceAttribute_t(25);
    /// Max block size in width.
    pub const hipDeviceAttributeMaxBlockDimX: hipDeviceAttribute_t = hipDeviceAttribute_t(26);
    /// Max block size in height.
    pub const hipDeviceAttributeMaxBlockDimY: hipDeviceAttribute_t = hipDeviceAttribute_t(27);
    /// Max block size in depth.
    pub const hipDeviceAttributeMaxBlockDimZ: hipDeviceAttribute_t = hipDeviceAttribute_t(28);
    /// Max grid size  in width.
    pub const hipDeviceAttributeMaxGridDimX: hipDeviceAttribute_t = hipDeviceAttribute_t(29);
    /// Max grid size  in height.
    pub const hipDeviceAttributeMaxGridDimY: hipDeviceAttribute_t = hipDeviceAttribute_t(30);
    /// Max grid size  in depth.
    pub const hipDeviceAttributeMaxGridDimZ: hipDeviceAttribute_t = hipDeviceAttribute_t(31);
    /// Maximum size of 1D surface.
    pub const hipDeviceAttributeMaxSurface1D: hipDeviceAttribute_t = hipDeviceAttribute_t(32);
    /// Cuda only. Maximum dimensions of 1D layered surface.
    pub const hipDeviceAttributeMaxSurface1DLayered: hipDeviceAttribute_t =
        hipDeviceAttribute_t(33);
    /// Maximum dimension (width, height) of 2D surface.
    pub const hipDeviceAttributeMaxSurface2D: hipDeviceAttribute_t = hipDeviceAttribute_t(34);
    /// Cuda only. Maximum dimensions of 2D layered surface.
    pub const hipDeviceAttributeMaxSurface2DLayered: hipDeviceAttribute_t =
        hipDeviceAttribute_t(35);
    /// Maximum dimension (width, height, depth) of 3D surface.
    pub const hipDeviceAttributeMaxSurface3D: hipDeviceAttribute_t = hipDeviceAttribute_t(36);
    /// Cuda only. Maximum dimensions of Cubemap surface.
    pub const hipDeviceAttributeMaxSurfaceCubemap: hipDeviceAttribute_t = hipDeviceAttribute_t(37);
    /// Cuda only. Maximum dimension of Cubemap layered
    /// surface.
    pub const hipDeviceAttributeMaxSurfaceCubemapLayered: hipDeviceAttribute_t =
        hipDeviceAttribute_t(38);
    /// Maximum size of 1D texture.
    pub const hipDeviceAttributeMaxTexture1DWidth: hipDeviceAttribute_t = hipDeviceAttribute_t(39);
    /// Maximum dimensions of 1D layered texture.
    pub const hipDeviceAttributeMaxTexture1DLayered: hipDeviceAttribute_t =
        hipDeviceAttribute_t(40);
    /// Maximum number of elements allocatable in a 1D linear
    /// texture. Use cudaDeviceGetTexture1DLinearMaxWidth()
    /// instead on Cuda.
    pub const hipDeviceAttributeMaxTexture1DLinear: hipDeviceAttribute_t = hipDeviceAttribute_t(41);
    /// Maximum size of 1D mipmapped texture.
    pub const hipDeviceAttributeMaxTexture1DMipmap: hipDeviceAttribute_t = hipDeviceAttribute_t(42);
    /// Maximum dimension width of 2D texture.
    pub const hipDeviceAttributeMaxTexture2DWidth: hipDeviceAttribute_t = hipDeviceAttribute_t(43);
    /// Maximum dimension hight of 2D texture.
    pub const hipDeviceAttributeMaxTexture2DHeight: hipDeviceAttribute_t = hipDeviceAttribute_t(44);
    /// Maximum dimensions of 2D texture if gather operations
    /// performed.
    pub const hipDeviceAttributeMaxTexture2DGather: hipDeviceAttribute_t = hipDeviceAttribute_t(45);
    /// Maximum dimensions of 2D layered texture.
    pub const hipDeviceAttributeMaxTexture2DLayered: hipDeviceAttribute_t =
        hipDeviceAttribute_t(46);
    /// Maximum dimensions (width, height, pitch) of 2D
    /// textures bound to pitched memory.
    pub const hipDeviceAttributeMaxTexture2DLinear: hipDeviceAttribute_t = hipDeviceAttribute_t(47);
    /// Maximum dimensions of 2D mipmapped texture.
    pub const hipDeviceAttributeMaxTexture2DMipmap: hipDeviceAttribute_t = hipDeviceAttribute_t(48);
    /// Maximum dimension width of 3D texture.
    pub const hipDeviceAttributeMaxTexture3DWidth: hipDeviceAttribute_t = hipDeviceAttribute_t(49);
    /// Maximum dimension height of 3D texture.
    pub const hipDeviceAttributeMaxTexture3DHeight: hipDeviceAttribute_t = hipDeviceAttribute_t(50);
    /// Maximum dimension depth of 3D texture.
    pub const hipDeviceAttributeMaxTexture3DDepth: hipDeviceAttribute_t = hipDeviceAttribute_t(51);
    /// Maximum dimensions of alternate 3D texture.
    pub const hipDeviceAttributeMaxTexture3DAlt: hipDeviceAttribute_t = hipDeviceAttribute_t(52);
    /// Maximum dimensions of Cubemap texture
    pub const hipDeviceAttributeMaxTextureCubemap: hipDeviceAttribute_t = hipDeviceAttribute_t(53);
    /// Maximum dimensions of Cubemap layered texture.
    pub const hipDeviceAttributeMaxTextureCubemapLayered: hipDeviceAttribute_t =
        hipDeviceAttribute_t(54);
    /// Maximum dimension of a block
    pub const hipDeviceAttributeMaxThreadsDim: hipDeviceAttribute_t = hipDeviceAttribute_t(55);
    /// Maximum number of threads per block.
    pub const hipDeviceAttributeMaxThreadsPerBlock: hipDeviceAttribute_t = hipDeviceAttribute_t(56);
    /// Maximum resident threads per multiprocessor.
    pub const hipDeviceAttributeMaxThreadsPerMultiProcessor: hipDeviceAttribute_t =
        hipDeviceAttribute_t(57);
    /// Maximum pitch in bytes allowed by memory copies
    pub const hipDeviceAttributeMaxPitch: hipDeviceAttribute_t = hipDeviceAttribute_t(58);
    /// Global memory bus width in bits.
    pub const hipDeviceAttributeMemoryBusWidth: hipDeviceAttribute_t = hipDeviceAttribute_t(59);
    /// Peak memory clock frequency in kilohertz.
    pub const hipDeviceAttributeMemoryClockRate: hipDeviceAttribute_t = hipDeviceAttribute_t(60);
    /// Minor compute capability version number.
    pub const hipDeviceAttributeComputeCapabilityMinor: hipDeviceAttribute_t =
        hipDeviceAttribute_t(61);
    /// Unique ID of device group on the same multi-GPU
    /// board
    pub const hipDeviceAttributeMultiGpuBoardGroupID: hipDeviceAttribute_t =
        hipDeviceAttribute_t(62);
    /// Number of multi-processors. When the GPU works in Compute
    /// Unit (CU) mode, this value equals the number of CUs;
    /// when in Workgroup Processor (WGP) mode, this value equels
    /// half of CUs, because a single WGP contains two CUs.
    pub const hipDeviceAttributeMultiprocessorCount: hipDeviceAttribute_t =
        hipDeviceAttribute_t(63);
    /// Previously hipDeviceAttributeName
    pub const hipDeviceAttributeUnused1: hipDeviceAttribute_t = hipDeviceAttribute_t(64);
    /// Device supports coherently accessing pageable memory
    /// without calling hipHostRegister on it
    pub const hipDeviceAttributePageableMemoryAccess: hipDeviceAttribute_t =
        hipDeviceAttribute_t(65);
    /// Device accesses pageable memory
    /// via the host's page tables
    pub const hipDeviceAttributePageableMemoryAccessUsesHostPageTables: hipDeviceAttribute_t =
        hipDeviceAttribute_t(66);
    /// PCI Bus ID.
    pub const hipDeviceAttributePciBusId: hipDeviceAttribute_t = hipDeviceAttribute_t(67);
    /// PCI Device ID. Returns pcie slot id
    pub const hipDeviceAttributePciDeviceId: hipDeviceAttribute_t = hipDeviceAttribute_t(68);
    /// PCI Domain Id.
    pub const hipDeviceAttributePciDomainId: hipDeviceAttribute_t = hipDeviceAttribute_t(69);
    pub const hipDeviceAttributePciDomainID: hipDeviceAttribute_t = hipDeviceAttribute_t(69);
    /// Maximum l2 persisting lines capacity in bytes
    pub const hipDeviceAttributePersistingL2CacheMaxSize: hipDeviceAttribute_t =
        hipDeviceAttribute_t(70);
    /// 32-bit registers available to a thread block. This
    /// number is shared by all thread blocks simultaneously
    /// resident on a multiprocessor.
    pub const hipDeviceAttributeMaxRegistersPerBlock: hipDeviceAttribute_t =
        hipDeviceAttribute_t(71);
    /// 32-bit registers available per block.
    pub const hipDeviceAttributeMaxRegistersPerMultiprocessor: hipDeviceAttribute_t =
        hipDeviceAttribute_t(72);
    /// Shared memory reserved by CUDA driver per
    /// block.
    pub const hipDeviceAttributeReservedSharedMemPerBlock: hipDeviceAttribute_t =
        hipDeviceAttribute_t(73);
    /// Maximum shared memory available per block in
    /// bytes.
    pub const hipDeviceAttributeMaxSharedMemoryPerBlock: hipDeviceAttribute_t =
        hipDeviceAttribute_t(74);
    /// Maximum shared memory per block usable by special
    /// opt in.
    pub const hipDeviceAttributeSharedMemPerBlockOptin: hipDeviceAttribute_t =
        hipDeviceAttribute_t(75);
    /// Shared memory available per multiprocessor.
    pub const hipDeviceAttributeSharedMemPerMultiprocessor: hipDeviceAttribute_t =
        hipDeviceAttribute_t(76);
    /// Cuda only. Performance ratio of single
    /// precision to double precision.
    pub const hipDeviceAttributeSingleToDoublePrecisionPerfRatio: hipDeviceAttribute_t =
        hipDeviceAttribute_t(77);
    /// Whether to support stream priorities.
    pub const hipDeviceAttributeStreamPrioritiesSupported: hipDeviceAttribute_t =
        hipDeviceAttribute_t(78);
    /// Alignment requirement for surfaces
    pub const hipDeviceAttributeSurfaceAlignment: hipDeviceAttribute_t = hipDeviceAttribute_t(79);
    /// Cuda only. Whether device is a Tesla device using TCC driver
    pub const hipDeviceAttributeTccDriver: hipDeviceAttribute_t = hipDeviceAttribute_t(80);
    /// Alignment requirement for textures
    pub const hipDeviceAttributeTextureAlignment: hipDeviceAttribute_t = hipDeviceAttribute_t(81);
    /// Pitch alignment requirement for 2D texture
    /// references bound to pitched memory;
    pub const hipDeviceAttributeTexturePitchAlignment: hipDeviceAttribute_t =
        hipDeviceAttribute_t(82);
    /// Constant memory size in bytes.
    pub const hipDeviceAttributeTotalConstantMemory: hipDeviceAttribute_t =
        hipDeviceAttribute_t(83);
    /// Global memory available on devicice.
    pub const hipDeviceAttributeTotalGlobalMem: hipDeviceAttribute_t = hipDeviceAttribute_t(84);
    /// Cuda only. An unified address space shared with the
    /// host.
    pub const hipDeviceAttributeUnifiedAddressing: hipDeviceAttribute_t = hipDeviceAttribute_t(85);
    /// Previously hipDeviceAttributeUuid
    pub const hipDeviceAttributeUnused2: hipDeviceAttribute_t = hipDeviceAttribute_t(86);
    /// Warp size in threads.
    pub const hipDeviceAttributeWarpSize: hipDeviceAttribute_t = hipDeviceAttribute_t(87);
    /// Device supports HIP Stream Ordered Memory Allocator
    pub const hipDeviceAttributeMemoryPoolsSupported: hipDeviceAttribute_t =
        hipDeviceAttribute_t(88);
    /// Device supports HIP virtual memory
    /// management
    pub const hipDeviceAttributeVirtualMemoryManagementSupported: hipDeviceAttribute_t =
        hipDeviceAttribute_t(89);
    /// Can device support host memory registration via
    /// hipHostRegister
    pub const hipDeviceAttributeHostRegisterSupported: hipDeviceAttribute_t =
        hipDeviceAttribute_t(90);
    /// Supported handle mask for HIP Stream
    /// Ordered Memory Allocator
    pub const hipDeviceAttributeMemoryPoolSupportedHandleTypes: hipDeviceAttribute_t =
        hipDeviceAttribute_t(91);
    /// NUMA ID of the cpu node closest to the device,
    /// or -1 when NUMA isn't supported
    pub const hipDeviceAttributeHostNumaId: hipDeviceAttribute_t = hipDeviceAttribute_t(92);
    /// Device supports DMABuf buffer sharing
    pub const hipDeviceAttributeDmaBufSupported: hipDeviceAttribute_t = hipDeviceAttribute_t(93);
    /// GPU Direct RDMA with HIP VMM is supported
    /// (requires DMA-Buf and HIP virtual memory
    /// management)
    pub const hipDeviceAttributeGPUDirectRDMAWithHipVMMSupported: hipDeviceAttribute_t =
        hipDeviceAttribute_t(94);
    /// Device supports exporting memory to a fabric handle
    pub const hipDeviceAttributeHandleTypeFabricSupported: hipDeviceAttribute_t =
        hipDeviceAttribute_t(95);
    /// Device supports host-allocated DMABuf buffer sharing
    pub const hipDeviceAttributeHostAllocDmaBufSupported: hipDeviceAttribute_t =
        hipDeviceAttribute_t(96);
    /// Device supports GPUDirect RDMA APIs
    pub const hipDeviceAttributeGPUDirectRDMASupported: hipDeviceAttribute_t =
        hipDeviceAttribute_t(97);
    /// Bitmask of
    /// hipFlushGPUDirectRDMAWritesOptions
    /// describing the flush paths the device
    /// supports
    pub const hipDeviceAttributeGPUDirectRDMAFlushWritesOptions: hipDeviceAttribute_t =
        hipDeviceAttribute_t(98);
    /// A hipGPUDirectRDMAWritesOrdering value
    /// giving the scope at which GPUDirect RDMA
    /// writes are naturally ordered, i.e. visible
    /// without an explicit flush
    pub const hipDeviceAttributeGPUDirectRDMAWritesOrdering: hipDeviceAttribute_t =
        hipDeviceAttribute_t(99);
    pub const hipDeviceAttributeCudaCompatibleEnd: hipDeviceAttribute_t =
        hipDeviceAttribute_t(9999);
    pub const hipDeviceAttributeAmdSpecificBegin: hipDeviceAttribute_t =
        hipDeviceAttribute_t(10000);
    pub const hipDeviceAttributeClockInstructionRate: hipDeviceAttribute_t =
        hipDeviceAttribute_t(10000);
    /// Previously hipDeviceAttributeArch
    pub const hipDeviceAttributeUnused3: hipDeviceAttribute_t = hipDeviceAttribute_t(10001);
    /// Maximum Shared Memory PerMultiprocessor.
    pub const hipDeviceAttributeMaxSharedMemoryPerMultiprocessor: hipDeviceAttribute_t =
        hipDeviceAttribute_t(10002);
    /// Previously hipDeviceAttributeGcnArch
    pub const hipDeviceAttributeUnused4: hipDeviceAttribute_t = hipDeviceAttribute_t(10003);
    /// Previously hipDeviceAttributeGcnArchName
    pub const hipDeviceAttributeUnused5: hipDeviceAttribute_t = hipDeviceAttribute_t(10004);
    /// Address of the HDP_MEM_COHERENCY_FLUSH_CNTL register
    pub const hipDeviceAttributeHdpMemFlushCntl: hipDeviceAttribute_t = hipDeviceAttribute_t(10005);
    /// Address of the HDP_REG_COHERENCY_FLUSH_CNTL register
    pub const hipDeviceAttributeHdpRegFlushCntl: hipDeviceAttribute_t = hipDeviceAttribute_t(10006);
    /// Supports cooperative launch on
    /// multiple devices with unmatched
    /// functions
    pub const hipDeviceAttributeCooperativeMultiDeviceUnmatchedFunc: hipDeviceAttribute_t =
        hipDeviceAttribute_t(10007);
    /// Supports cooperative launch on
    /// multiple devices with unmatched
    /// grid dimensions
    pub const hipDeviceAttributeCooperativeMultiDeviceUnmatchedGridDim: hipDeviceAttribute_t =
        hipDeviceAttribute_t(10008);
    /// Supports cooperative launch on
    /// multiple devices with unmatched
    /// block dimensions
    pub const hipDeviceAttributeCooperativeMultiDeviceUnmatchedBlockDim: hipDeviceAttribute_t =
        hipDeviceAttribute_t(10009);
    /// Supports cooperative launch on
    /// multiple devices with unmatched
    /// shared memories
    pub const hipDeviceAttributeCooperativeMultiDeviceUnmatchedSharedMem: hipDeviceAttribute_t =
        hipDeviceAttribute_t(10010);
    /// Whether it is LargeBar
    pub const hipDeviceAttributeIsLargeBar: hipDeviceAttribute_t = hipDeviceAttribute_t(10011);
    /// Revision of the GPU in this device
    pub const hipDeviceAttributeAsicRevision: hipDeviceAttribute_t = hipDeviceAttribute_t(10012);
    /// '1' if Device supports hipStreamWaitValue32() and
    /// hipStreamWaitValue64(), '0' otherwise.
    pub const hipDeviceAttributeCanUseStreamWaitValue: hipDeviceAttribute_t =
        hipDeviceAttribute_t(10013);
    /// '1' if Device supports image, '0' otherwise.
    pub const hipDeviceAttributeImageSupport: hipDeviceAttribute_t = hipDeviceAttribute_t(10014);
    /// All available physical compute
    /// units for the device
    pub const hipDeviceAttributePhysicalMultiProcessorCount: hipDeviceAttribute_t =
        hipDeviceAttribute_t(10015);
    /// '1' if Device supports fine grain, '0' otherwise
    pub const hipDeviceAttributeFineGrainSupport: hipDeviceAttribute_t =
        hipDeviceAttribute_t(10016);
    /// Constant frequency of wall clock in kilohertz.
    pub const hipDeviceAttributeWallClockRate: hipDeviceAttribute_t = hipDeviceAttribute_t(10017);
    /// Number of XCC(s) in the device’s current
    /// compute partition(XCP).
    /// An XCC is AMD’s fundamental GPU compute tile.
    /// Devices like MI300X include multiple XCCs
    /// per package. Value varies by boot‑time
    /// partition mode(compute or memory).
    /// Partition modes can be set using amd‑smi.
    pub const hipDeviceAttributeNumberOfXccs: hipDeviceAttribute_t = hipDeviceAttribute_t(10018);
    /// Max number of available (directly or
    /// indirectly addressable) VGPRs per thread in
    /// DWORDs.
    pub const hipDeviceAttributeMaxAvailableVgprsPerThread: hipDeviceAttribute_t =
        hipDeviceAttribute_t(10019);
    /// GPU Manufacturer device id
    pub const hipDeviceAttributePciChipId: hipDeviceAttribute_t = hipDeviceAttribute_t(10020);
    /// '1' if Device supports expert scheduling mode,
    /// '0' otherwise.
    pub const hipDeviceAttributeExpertSchedMode: hipDeviceAttribute_t = hipDeviceAttribute_t(10021);
    /// Maximum number of dynamic data prefetch regions
    /// per kernel launch (0 if unsupported).
    pub const hipDeviceAttributeMaxDynDataPrefetchRegions: hipDeviceAttribute_t =
        hipDeviceAttribute_t(10022);
    pub const hipDeviceAttributeAmdSpecificEnd: hipDeviceAttribute_t = hipDeviceAttribute_t(19999);
    pub const hipDeviceAttributeVendorSpecificBegin: hipDeviceAttribute_t =
        hipDeviceAttribute_t(20000);
}
#[repr(transparent)]
/// hipDeviceAttribute_t
/// hipDeviceAttributeUnused number: 5
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipDeviceAttribute_t(pub ::core::ffi::c_int);
impl hipDriverProcAddressQueryResult {
    pub const HIP_GET_PROC_ADDRESS_SUCCESS: hipDriverProcAddressQueryResult =
        hipDriverProcAddressQueryResult(0);
    pub const HIP_GET_PROC_ADDRESS_SYMBOL_NOT_FOUND: hipDriverProcAddressQueryResult =
        hipDriverProcAddressQueryResult(1);
    pub const HIP_GET_PROC_ADDRESS_VERSION_NOT_SUFFICIENT: hipDriverProcAddressQueryResult =
        hipDriverProcAddressQueryResult(2);
}
#[repr(transparent)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipDriverProcAddressQueryResult(pub ::core::ffi::c_int);
impl hipComputeMode {
    pub const hipComputeModeDefault: hipComputeMode = hipComputeMode(0);
    pub const hipComputeModeExclusive: hipComputeMode = hipComputeMode(1);
    pub const hipComputeModeProhibited: hipComputeMode = hipComputeMode(2);
    pub const hipComputeModeExclusiveProcess: hipComputeMode = hipComputeMode(3);
}
#[repr(transparent)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipComputeMode(pub ::core::ffi::c_int);
impl hipFlushGPUDirectRDMAWritesOptions {
    pub const hipFlushGPUDirectRDMAWritesOptionHost: hipFlushGPUDirectRDMAWritesOptions =
        hipFlushGPUDirectRDMAWritesOptions(1);
    pub const hipFlushGPUDirectRDMAWritesOptionMemOps: hipFlushGPUDirectRDMAWritesOptions =
        hipFlushGPUDirectRDMAWritesOptions(2);
}
#[repr(transparent)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipFlushGPUDirectRDMAWritesOptions(pub ::core::ffi::c_int);
impl hipGPUDirectRDMAWritesOrdering {
    pub const hipGPUDirectRDMAWritesOrderingNone: hipGPUDirectRDMAWritesOrdering =
        hipGPUDirectRDMAWritesOrdering(0);
    pub const hipGPUDirectRDMAWritesOrderingOwner: hipGPUDirectRDMAWritesOrdering =
        hipGPUDirectRDMAWritesOrdering(100);
    pub const hipGPUDirectRDMAWritesOrderingAllDevices: hipGPUDirectRDMAWritesOrdering =
        hipGPUDirectRDMAWritesOrdering(200);
}
#[repr(transparent)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipGPUDirectRDMAWritesOrdering(pub ::core::ffi::c_int);
impl hipFlushGPUDirectRDMAWritesTarget {
    /// Memory of the current HIP device
    pub const hipFlushGPUDirectRDMAWritesTargetCurrentDevice: hipFlushGPUDirectRDMAWritesTarget =
        hipFlushGPUDirectRDMAWritesTarget(0);
}
#[repr(transparent)]
/// The target of a hipDeviceFlushGPUDirectRDMAWrites operation.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipFlushGPUDirectRDMAWritesTarget(pub ::core::ffi::c_int);
impl hipFlushGPUDirectRDMAWritesScope {
    /// Visible to the device owning the memory
    pub const hipFlushGPUDirectRDMAWritesToOwner: hipFlushGPUDirectRDMAWritesScope =
        hipFlushGPUDirectRDMAWritesScope(100);
    /// Visible to all HIP devices
    pub const hipFlushGPUDirectRDMAWritesToAllDevices: hipFlushGPUDirectRDMAWritesScope =
        hipFlushGPUDirectRDMAWritesScope(200);
}
#[repr(transparent)]
/// The scope at which hipDeviceFlushGPUDirectRDMAWrites makes pending remote writes visible.
/// The enumerator values match hipGPUDirectRDMAWritesOrdering, so a device whose
/// hipDeviceAttributeGPUDirectRDMAWritesOrdering is greater than or equal to the requested
/// scope already orders those writes and needs no explicit flush.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipFlushGPUDirectRDMAWritesScope(pub ::core::ffi::c_int);
/// @defgroup DriverTypes Driver Types
///  @{
///  This section describes the driver data types.
pub type hipDeviceptr_t = *mut ::core::ffi::c_void;
impl hipChannelFormatKind {
    /// Signed channel format
    pub const hipChannelFormatKindSigned: hipChannelFormatKind = hipChannelFormatKind(0);
    /// Unsigned channel format
    pub const hipChannelFormatKindUnsigned: hipChannelFormatKind = hipChannelFormatKind(1);
    /// Float channel format
    pub const hipChannelFormatKindFloat: hipChannelFormatKind = hipChannelFormatKind(2);
    /// No channel format
    pub const hipChannelFormatKindNone: hipChannelFormatKind = hipChannelFormatKind(3);
}
#[repr(transparent)]
/// HIP channel format kinds
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipChannelFormatKind(pub ::core::ffi::c_int);
/// HIP channel format descriptor
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct hipChannelFormatDesc {
    pub x: ::core::ffi::c_int,
    pub y: ::core::ffi::c_int,
    pub z: ::core::ffi::c_int,
    pub w: ::core::ffi::c_int,
    /// Channel format kind
    pub f: hipChannelFormatKind,
}
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug)]
pub struct hipArray {
    _unused: [u8; 0],
}
pub type hipArray_t = *mut hipArray;
pub type hipArray_const_t = *const hipArray;
impl hipArray_Format {
    /// Unsigned 8-bit array format
    pub const HIP_AD_FORMAT_UNSIGNED_INT8: hipArray_Format = hipArray_Format(1);
    /// Unsigned 16-bit array format
    pub const HIP_AD_FORMAT_UNSIGNED_INT16: hipArray_Format = hipArray_Format(2);
    /// Unsigned 32-bit array format
    pub const HIP_AD_FORMAT_UNSIGNED_INT32: hipArray_Format = hipArray_Format(3);
    /// Signed 8-bit array format
    pub const HIP_AD_FORMAT_SIGNED_INT8: hipArray_Format = hipArray_Format(8);
    /// Signed 16-bit array format
    pub const HIP_AD_FORMAT_SIGNED_INT16: hipArray_Format = hipArray_Format(9);
    /// Signed 32-bit array format
    pub const HIP_AD_FORMAT_SIGNED_INT32: hipArray_Format = hipArray_Format(10);
    /// Half array format
    pub const HIP_AD_FORMAT_HALF: hipArray_Format = hipArray_Format(16);
    /// Float array format
    pub const HIP_AD_FORMAT_FLOAT: hipArray_Format = hipArray_Format(32);
}
#[repr(transparent)]
/// HIP array format
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipArray_Format(pub ::core::ffi::c_int);
/// HIP array descriptor
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct HIP_ARRAY_DESCRIPTOR {
    /// Width of the array
    pub Width: usize,
    /// Height of the array
    pub Height: usize,
    /// Format of the array
    pub Format: hipArray_Format,
    /// Number of channels of the array
    pub NumChannels: ::core::ffi::c_uint,
}
/// HIP 3D array descriptor
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct HIP_ARRAY3D_DESCRIPTOR {
    /// Width of the array
    pub Width: usize,
    /// Height of the array
    pub Height: usize,
    /// Depth of the array
    pub Depth: usize,
    /// Format of the array
    pub Format: hipArray_Format,
    /// Number of channels of the array
    pub NumChannels: ::core::ffi::c_uint,
    /// Flags of the array
    pub Flags: ::core::ffi::c_uint,
}
/// HIP 2D memory copy parameters
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct hip_Memcpy2D {
    /// Source width in bytes
    pub srcXInBytes: usize,
    /// Source height
    pub srcY: usize,
    /// Source memory type
    pub srcMemoryType: hipMemoryType,
    /// Source pointer
    pub srcHost: *const ::core::ffi::c_void,
    /// Source device
    pub srcDevice: hipDeviceptr_t,
    /// Source array
    pub srcArray: hipArray_t,
    /// Source pitch
    pub srcPitch: usize,
    /// Destination width in bytes
    pub dstXInBytes: usize,
    /// Destination height
    pub dstY: usize,
    /// Destination memory type
    pub dstMemoryType: hipMemoryType,
    /// Destination pointer
    pub dstHost: *mut ::core::ffi::c_void,
    /// Destination device
    pub dstDevice: hipDeviceptr_t,
    /// Destination array
    pub dstArray: hipArray_t,
    /// Destination pitch
    pub dstPitch: usize,
    /// Width in bytes of the 2D memory copy
    pub WidthInBytes: usize,
    /// Height of the 2D memory copy
    pub Height: usize,
}
/// HIP mipmapped array
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct hipMipmappedArray {
    /// Data pointer of the mipmapped array
    pub data: *mut ::core::ffi::c_void,
    /// Description of the mipmapped array
    pub desc: hipChannelFormatDesc,
    /// Type of the mipmapped array
    pub type_: ::core::ffi::c_uint,
    /// Width of the mipmapped array
    pub width: ::core::ffi::c_uint,
    /// Height of the mipmapped array
    pub height: ::core::ffi::c_uint,
    /// Depth of the mipmapped array
    pub depth: ::core::ffi::c_uint,
    /// Minimum level of the mipmapped array
    pub min_mipmap_level: ::core::ffi::c_uint,
    /// Maximum level of the mipmapped array
    pub max_mipmap_level: ::core::ffi::c_uint,
    /// Flags of the mipmapped array
    pub flags: ::core::ffi::c_uint,
    /// Format of the mipmapped array
    pub format: hipArray_Format,
    /// Number of channels of the mipmapped array
    pub num_channels: ::core::ffi::c_uint,
}
/// HIP mipmapped array pointer
pub type hipMipmappedArray_t = *mut hipMipmappedArray;
pub type hipmipmappedArray = hipMipmappedArray_t;
pub type hipMipmappedArray_const_t = *const hipMipmappedArray;
impl hipResourceType {
    /// Array resource
    pub const hipResourceTypeArray: hipResourceType = hipResourceType(0);
    /// Mipmapped array resource
    pub const hipResourceTypeMipmappedArray: hipResourceType = hipResourceType(1);
    /// Linear resource
    pub const hipResourceTypeLinear: hipResourceType = hipResourceType(2);
    /// Pitch 2D resource
    pub const hipResourceTypePitch2D: hipResourceType = hipResourceType(3);
}
#[repr(transparent)]
/// HIP resource types
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipResourceType(pub ::core::ffi::c_int);
impl HIPresourcetype_enum {
    /// Array resource
    pub const HIP_RESOURCE_TYPE_ARRAY: HIPresourcetype_enum = HIPresourcetype_enum(0);
    /// Mipmapped array resource
    pub const HIP_RESOURCE_TYPE_MIPMAPPED_ARRAY: HIPresourcetype_enum = HIPresourcetype_enum(1);
    /// Linear resource
    pub const HIP_RESOURCE_TYPE_LINEAR: HIPresourcetype_enum = HIPresourcetype_enum(2);
    /// Pitch 2D resource
    pub const HIP_RESOURCE_TYPE_PITCH2D: HIPresourcetype_enum = HIPresourcetype_enum(3);
}
#[repr(transparent)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct HIPresourcetype_enum(pub ::core::ffi::c_int);
pub use self::HIPresourcetype_enum as HIPresourcetype;
pub use self::HIPresourcetype_enum as hipResourcetype;
impl HIPaddress_mode_enum {
    /// Wrap address mode
    pub const HIP_TR_ADDRESS_MODE_WRAP: HIPaddress_mode_enum = HIPaddress_mode_enum(0);
    /// Clamp address mode
    pub const HIP_TR_ADDRESS_MODE_CLAMP: HIPaddress_mode_enum = HIPaddress_mode_enum(1);
    /// Mirror address mode
    pub const HIP_TR_ADDRESS_MODE_MIRROR: HIPaddress_mode_enum = HIPaddress_mode_enum(2);
    /// Border address mode
    pub const HIP_TR_ADDRESS_MODE_BORDER: HIPaddress_mode_enum = HIPaddress_mode_enum(3);
}
#[repr(transparent)]
/// HIP texture address modes
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct HIPaddress_mode_enum(pub ::core::ffi::c_int);
/// HIP texture address modes
pub use self::HIPaddress_mode_enum as HIPaddress_mode;
impl HIPfilter_mode_enum {
    /// Filter mode point
    pub const HIP_TR_FILTER_MODE_POINT: HIPfilter_mode_enum = HIPfilter_mode_enum(0);
    /// Filter mode linear
    pub const HIP_TR_FILTER_MODE_LINEAR: HIPfilter_mode_enum = HIPfilter_mode_enum(1);
}
#[repr(transparent)]
/// HIP filter modes
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct HIPfilter_mode_enum(pub ::core::ffi::c_int);
/// HIP filter modes
pub use self::HIPfilter_mode_enum as HIPfilter_mode;
/// HIP texture descriptor
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct HIP_TEXTURE_DESC_st {
    /// Address modes
    pub addressMode: [HIPaddress_mode; 3usize],
    /// Filter mode
    pub filterMode: HIPfilter_mode,
    /// Flags
    pub flags: ::core::ffi::c_uint,
    /// Maximum anisotropy ratio
    pub maxAnisotropy: ::core::ffi::c_uint,
    /// Mipmap filter mode
    pub mipmapFilterMode: HIPfilter_mode,
    /// Mipmap level bias
    pub mipmapLevelBias: f32,
    /// Mipmap minimum level clamp
    pub minMipmapLevelClamp: f32,
    /// Mipmap maximum level clamp
    pub maxMipmapLevelClamp: f32,
    /// Border Color
    pub borderColor: [f32; 4usize],
    pub reserved: [::core::ffi::c_int; 12usize],
}
/// HIP texture descriptor
pub type HIP_TEXTURE_DESC = HIP_TEXTURE_DESC_st;
impl hipResourceViewFormat {
    /// No resource view format (use underlying resource format)
    pub const hipResViewFormatNone: hipResourceViewFormat = hipResourceViewFormat(0);
    /// 1 channel, unsigned 8-bit integers
    pub const hipResViewFormatUnsignedChar1: hipResourceViewFormat = hipResourceViewFormat(1);
    /// 2 channels, unsigned 8-bit integers
    pub const hipResViewFormatUnsignedChar2: hipResourceViewFormat = hipResourceViewFormat(2);
    /// 4 channels, unsigned 8-bit integers
    pub const hipResViewFormatUnsignedChar4: hipResourceViewFormat = hipResourceViewFormat(3);
    /// 1 channel, signed 8-bit integers
    pub const hipResViewFormatSignedChar1: hipResourceViewFormat = hipResourceViewFormat(4);
    /// 2 channels, signed 8-bit integers
    pub const hipResViewFormatSignedChar2: hipResourceViewFormat = hipResourceViewFormat(5);
    /// 4 channels, signed 8-bit integers
    pub const hipResViewFormatSignedChar4: hipResourceViewFormat = hipResourceViewFormat(6);
    /// 1 channel, unsigned 16-bit integers
    pub const hipResViewFormatUnsignedShort1: hipResourceViewFormat = hipResourceViewFormat(7);
    /// 2 channels, unsigned 16-bit integers
    pub const hipResViewFormatUnsignedShort2: hipResourceViewFormat = hipResourceViewFormat(8);
    /// 4 channels, unsigned 16-bit integers
    pub const hipResViewFormatUnsignedShort4: hipResourceViewFormat = hipResourceViewFormat(9);
    /// 1 channel, signed 16-bit integers
    pub const hipResViewFormatSignedShort1: hipResourceViewFormat = hipResourceViewFormat(10);
    /// 2 channels, signed 16-bit integers
    pub const hipResViewFormatSignedShort2: hipResourceViewFormat = hipResourceViewFormat(11);
    /// 4 channels, signed 16-bit integers
    pub const hipResViewFormatSignedShort4: hipResourceViewFormat = hipResourceViewFormat(12);
    /// 1 channel, unsigned 32-bit integers
    pub const hipResViewFormatUnsignedInt1: hipResourceViewFormat = hipResourceViewFormat(13);
    /// 2 channels, unsigned 32-bit integers
    pub const hipResViewFormatUnsignedInt2: hipResourceViewFormat = hipResourceViewFormat(14);
    /// 4 channels, unsigned 32-bit integers
    pub const hipResViewFormatUnsignedInt4: hipResourceViewFormat = hipResourceViewFormat(15);
    /// 1 channel, signed 32-bit integers
    pub const hipResViewFormatSignedInt1: hipResourceViewFormat = hipResourceViewFormat(16);
    /// 2 channels, signed 32-bit integers
    pub const hipResViewFormatSignedInt2: hipResourceViewFormat = hipResourceViewFormat(17);
    /// 4 channels, signed 32-bit integers
    pub const hipResViewFormatSignedInt4: hipResourceViewFormat = hipResourceViewFormat(18);
    /// 1 channel, 16-bit floating point
    pub const hipResViewFormatHalf1: hipResourceViewFormat = hipResourceViewFormat(19);
    /// 2 channels, 16-bit floating point
    pub const hipResViewFormatHalf2: hipResourceViewFormat = hipResourceViewFormat(20);
    /// 4 channels, 16-bit floating point
    pub const hipResViewFormatHalf4: hipResourceViewFormat = hipResourceViewFormat(21);
    /// 1 channel, 32-bit floating point
    pub const hipResViewFormatFloat1: hipResourceViewFormat = hipResourceViewFormat(22);
    /// 2 channels, 32-bit floating point
    pub const hipResViewFormatFloat2: hipResourceViewFormat = hipResourceViewFormat(23);
    /// 4 channels, 32-bit floating point
    pub const hipResViewFormatFloat4: hipResourceViewFormat = hipResourceViewFormat(24);
    /// Block-compressed 1
    pub const hipResViewFormatUnsignedBlockCompressed1: hipResourceViewFormat =
        hipResourceViewFormat(25);
    /// Block-compressed 2
    pub const hipResViewFormatUnsignedBlockCompressed2: hipResourceViewFormat =
        hipResourceViewFormat(26);
    /// Block-compressed 3
    pub const hipResViewFormatUnsignedBlockCompressed3: hipResourceViewFormat =
        hipResourceViewFormat(27);
    /// Block-compressed 4 unsigned
    pub const hipResViewFormatUnsignedBlockCompressed4: hipResourceViewFormat =
        hipResourceViewFormat(28);
    /// Block-compressed 4 signed
    pub const hipResViewFormatSignedBlockCompressed4: hipResourceViewFormat =
        hipResourceViewFormat(29);
    /// Block-compressed 5 unsigned
    pub const hipResViewFormatUnsignedBlockCompressed5: hipResourceViewFormat =
        hipResourceViewFormat(30);
    /// Block-compressed 5 signed
    pub const hipResViewFormatSignedBlockCompressed5: hipResourceViewFormat =
        hipResourceViewFormat(31);
    /// Block-compressed 6 unsigned half-float
    pub const hipResViewFormatUnsignedBlockCompressed6H: hipResourceViewFormat =
        hipResourceViewFormat(32);
    /// Block-compressed 6 signed half-float
    pub const hipResViewFormatSignedBlockCompressed6H: hipResourceViewFormat =
        hipResourceViewFormat(33);
    /// Block-compressed 7
    pub const hipResViewFormatUnsignedBlockCompressed7: hipResourceViewFormat =
        hipResourceViewFormat(34);
}
#[repr(transparent)]
/// HIP texture resource view formats
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipResourceViewFormat(pub ::core::ffi::c_int);
impl HIPresourceViewFormat_enum {
    /// No resource view format (use underlying resource format)
    pub const HIP_RES_VIEW_FORMAT_NONE: HIPresourceViewFormat_enum = HIPresourceViewFormat_enum(0);
    /// 1 channel, unsigned 8-bit integers
    pub const HIP_RES_VIEW_FORMAT_UINT_1X8: HIPresourceViewFormat_enum =
        HIPresourceViewFormat_enum(1);
    /// 2 channels, unsigned 8-bit integers
    pub const HIP_RES_VIEW_FORMAT_UINT_2X8: HIPresourceViewFormat_enum =
        HIPresourceViewFormat_enum(2);
    /// 4 channels, unsigned 8-bit integers
    pub const HIP_RES_VIEW_FORMAT_UINT_4X8: HIPresourceViewFormat_enum =
        HIPresourceViewFormat_enum(3);
    /// 1 channel, signed 8-bit integers
    pub const HIP_RES_VIEW_FORMAT_SINT_1X8: HIPresourceViewFormat_enum =
        HIPresourceViewFormat_enum(4);
    /// 2 channels, signed 8-bit integers
    pub const HIP_RES_VIEW_FORMAT_SINT_2X8: HIPresourceViewFormat_enum =
        HIPresourceViewFormat_enum(5);
    /// 4 channels, signed 8-bit integers
    pub const HIP_RES_VIEW_FORMAT_SINT_4X8: HIPresourceViewFormat_enum =
        HIPresourceViewFormat_enum(6);
    /// 1 channel, unsigned 16-bit integers
    pub const HIP_RES_VIEW_FORMAT_UINT_1X16: HIPresourceViewFormat_enum =
        HIPresourceViewFormat_enum(7);
    /// 2 channels, unsigned 16-bit integers
    pub const HIP_RES_VIEW_FORMAT_UINT_2X16: HIPresourceViewFormat_enum =
        HIPresourceViewFormat_enum(8);
    /// 4 channels, unsigned 16-bit integers
    pub const HIP_RES_VIEW_FORMAT_UINT_4X16: HIPresourceViewFormat_enum =
        HIPresourceViewFormat_enum(9);
    /// 1 channel, signed 16-bit integers
    pub const HIP_RES_VIEW_FORMAT_SINT_1X16: HIPresourceViewFormat_enum =
        HIPresourceViewFormat_enum(10);
    /// 2 channels, signed 16-bit integers
    pub const HIP_RES_VIEW_FORMAT_SINT_2X16: HIPresourceViewFormat_enum =
        HIPresourceViewFormat_enum(11);
    /// 4 channels, signed 16-bit integers
    pub const HIP_RES_VIEW_FORMAT_SINT_4X16: HIPresourceViewFormat_enum =
        HIPresourceViewFormat_enum(12);
    /// 1 channel, unsigned 32-bit integers
    pub const HIP_RES_VIEW_FORMAT_UINT_1X32: HIPresourceViewFormat_enum =
        HIPresourceViewFormat_enum(13);
    /// 2 channels, unsigned 32-bit integers
    pub const HIP_RES_VIEW_FORMAT_UINT_2X32: HIPresourceViewFormat_enum =
        HIPresourceViewFormat_enum(14);
    /// 4 channels, unsigned 32-bit integers
    pub const HIP_RES_VIEW_FORMAT_UINT_4X32: HIPresourceViewFormat_enum =
        HIPresourceViewFormat_enum(15);
    /// 1 channel, signed 32-bit integers
    pub const HIP_RES_VIEW_FORMAT_SINT_1X32: HIPresourceViewFormat_enum =
        HIPresourceViewFormat_enum(16);
    /// 2 channels, signed 32-bit integers
    pub const HIP_RES_VIEW_FORMAT_SINT_2X32: HIPresourceViewFormat_enum =
        HIPresourceViewFormat_enum(17);
    /// 4 channels, signed 32-bit integers
    pub const HIP_RES_VIEW_FORMAT_SINT_4X32: HIPresourceViewFormat_enum =
        HIPresourceViewFormat_enum(18);
    /// 1 channel, 16-bit floating point
    pub const HIP_RES_VIEW_FORMAT_FLOAT_1X16: HIPresourceViewFormat_enum =
        HIPresourceViewFormat_enum(19);
    /// 2 channels, 16-bit floating point
    pub const HIP_RES_VIEW_FORMAT_FLOAT_2X16: HIPresourceViewFormat_enum =
        HIPresourceViewFormat_enum(20);
    /// 4 channels, 16-bit floating point
    pub const HIP_RES_VIEW_FORMAT_FLOAT_4X16: HIPresourceViewFormat_enum =
        HIPresourceViewFormat_enum(21);
    /// 1 channel, 32-bit floating point
    pub const HIP_RES_VIEW_FORMAT_FLOAT_1X32: HIPresourceViewFormat_enum =
        HIPresourceViewFormat_enum(22);
    /// 2 channels, 32-bit floating point
    pub const HIP_RES_VIEW_FORMAT_FLOAT_2X32: HIPresourceViewFormat_enum =
        HIPresourceViewFormat_enum(23);
    /// 4 channels, 32-bit floating point
    pub const HIP_RES_VIEW_FORMAT_FLOAT_4X32: HIPresourceViewFormat_enum =
        HIPresourceViewFormat_enum(24);
    /// Block-compressed 1
    pub const HIP_RES_VIEW_FORMAT_UNSIGNED_BC1: HIPresourceViewFormat_enum =
        HIPresourceViewFormat_enum(25);
    /// Block-compressed 2
    pub const HIP_RES_VIEW_FORMAT_UNSIGNED_BC2: HIPresourceViewFormat_enum =
        HIPresourceViewFormat_enum(26);
    /// Block-compressed 3
    pub const HIP_RES_VIEW_FORMAT_UNSIGNED_BC3: HIPresourceViewFormat_enum =
        HIPresourceViewFormat_enum(27);
    /// Block-compressed 4 unsigned
    pub const HIP_RES_VIEW_FORMAT_UNSIGNED_BC4: HIPresourceViewFormat_enum =
        HIPresourceViewFormat_enum(28);
    /// Block-compressed 4 signed
    pub const HIP_RES_VIEW_FORMAT_SIGNED_BC4: HIPresourceViewFormat_enum =
        HIPresourceViewFormat_enum(29);
    /// Block-compressed 5 unsigned
    pub const HIP_RES_VIEW_FORMAT_UNSIGNED_BC5: HIPresourceViewFormat_enum =
        HIPresourceViewFormat_enum(30);
    /// Block-compressed 5 signed
    pub const HIP_RES_VIEW_FORMAT_SIGNED_BC5: HIPresourceViewFormat_enum =
        HIPresourceViewFormat_enum(31);
    /// Block-compressed 6 unsigned half-float
    pub const HIP_RES_VIEW_FORMAT_UNSIGNED_BC6H: HIPresourceViewFormat_enum =
        HIPresourceViewFormat_enum(32);
    /// Block-compressed 6 signed half-float
    pub const HIP_RES_VIEW_FORMAT_SIGNED_BC6H: HIPresourceViewFormat_enum =
        HIPresourceViewFormat_enum(33);
    /// Block-compressed 7
    pub const HIP_RES_VIEW_FORMAT_UNSIGNED_BC7: HIPresourceViewFormat_enum =
        HIPresourceViewFormat_enum(34);
}
#[repr(transparent)]
/// HIP texture resource view formats
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct HIPresourceViewFormat_enum(pub ::core::ffi::c_int);
/// HIP texture resource view formats
pub use self::HIPresourceViewFormat_enum as HIPresourceViewFormat;
/// HIP resource descriptor
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Copy, Clone)]
pub struct hipResourceDesc {
    /// Resource type
    pub resType: hipResourceType,
    pub res: hipResourceDesc__bindgen_ty_1,
}
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Copy, Clone)]
pub union hipResourceDesc__bindgen_ty_1 {
    pub array: hipResourceDesc__bindgen_ty_1__bindgen_ty_1,
    pub mipmap: hipResourceDesc__bindgen_ty_1__bindgen_ty_2,
    pub linear: hipResourceDesc__bindgen_ty_1__bindgen_ty_3,
    pub pitch2D: hipResourceDesc__bindgen_ty_1__bindgen_ty_4,
}
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct hipResourceDesc__bindgen_ty_1__bindgen_ty_1 {
    /// HIP array
    pub array: hipArray_t,
}
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct hipResourceDesc__bindgen_ty_1__bindgen_ty_2 {
    /// HIP mipmapped array
    pub mipmap: hipMipmappedArray_t,
}
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct hipResourceDesc__bindgen_ty_1__bindgen_ty_3 {
    /// Device pointer
    pub devPtr: *mut ::core::ffi::c_void,
    /// Channel format description
    pub desc: hipChannelFormatDesc,
    /// Size in bytes
    pub sizeInBytes: usize,
}
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct hipResourceDesc__bindgen_ty_1__bindgen_ty_4 {
    /// Device pointer
    pub devPtr: *mut ::core::ffi::c_void,
    /// Channel format description
    pub desc: hipChannelFormatDesc,
    /// Width of the array in elements
    pub width: usize,
    /// Height of the array in elements
    pub height: usize,
    /// Pitch between two rows in bytes
    pub pitchInBytes: usize,
}
/// HIP resource view descriptor struct
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Copy, Clone)]
pub struct HIP_RESOURCE_DESC_st {
    /// Resource type
    pub resType: HIPresourcetype,
    pub res: HIP_RESOURCE_DESC_st__bindgen_ty_1,
    /// Flags (must be zero)
    pub flags: ::core::ffi::c_uint,
}
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Copy, Clone)]
pub union HIP_RESOURCE_DESC_st__bindgen_ty_1 {
    pub array: HIP_RESOURCE_DESC_st__bindgen_ty_1__bindgen_ty_1,
    pub mipmap: HIP_RESOURCE_DESC_st__bindgen_ty_1__bindgen_ty_2,
    pub linear: HIP_RESOURCE_DESC_st__bindgen_ty_1__bindgen_ty_3,
    pub pitch2D: HIP_RESOURCE_DESC_st__bindgen_ty_1__bindgen_ty_4,
    pub reserved: HIP_RESOURCE_DESC_st__bindgen_ty_1__bindgen_ty_5,
}
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct HIP_RESOURCE_DESC_st__bindgen_ty_1__bindgen_ty_1 {
    /// HIP array
    pub hArray: hipArray_t,
}
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct HIP_RESOURCE_DESC_st__bindgen_ty_1__bindgen_ty_2 {
    /// HIP mipmapped array
    pub hMipmappedArray: hipMipmappedArray_t,
}
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct HIP_RESOURCE_DESC_st__bindgen_ty_1__bindgen_ty_3 {
    /// Device pointer
    pub devPtr: hipDeviceptr_t,
    /// Array format
    pub format: hipArray_Format,
    /// Channels per array element
    pub numChannels: ::core::ffi::c_uint,
    /// Size in bytes
    pub sizeInBytes: usize,
}
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct HIP_RESOURCE_DESC_st__bindgen_ty_1__bindgen_ty_4 {
    /// Device pointer
    pub devPtr: hipDeviceptr_t,
    /// Array format
    pub format: hipArray_Format,
    /// Channels per array element
    pub numChannels: ::core::ffi::c_uint,
    /// Width of the array in elements
    pub width: usize,
    /// Height of the array in elements
    pub height: usize,
    /// Pitch between two rows in bytes
    pub pitchInBytes: usize,
}
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct HIP_RESOURCE_DESC_st__bindgen_ty_1__bindgen_ty_5 {
    pub reserved: [::core::ffi::c_int; 32usize],
}
/// HIP resource view descriptor struct
pub type HIP_RESOURCE_DESC = HIP_RESOURCE_DESC_st;
/// HIP resource view descriptor
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct hipResourceViewDesc {
    /// Resource view format
    pub format: hipResourceViewFormat,
    /// Width of the resource view
    pub width: usize,
    /// Height of the resource view
    pub height: usize,
    /// Depth of the resource view
    pub depth: usize,
    /// First defined mipmap level
    pub firstMipmapLevel: ::core::ffi::c_uint,
    /// Last defined mipmap level
    pub lastMipmapLevel: ::core::ffi::c_uint,
    /// First layer index
    pub firstLayer: ::core::ffi::c_uint,
    /// Last layer index
    pub lastLayer: ::core::ffi::c_uint,
}
/// Resource view descriptor
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct HIP_RESOURCE_VIEW_DESC_st {
    /// Resource view format
    pub format: HIPresourceViewFormat,
    /// Width of the resource view
    pub width: usize,
    /// Height of the resource view
    pub height: usize,
    /// Depth of the resource view
    pub depth: usize,
    /// First defined mipmap level
    pub firstMipmapLevel: ::core::ffi::c_uint,
    /// Last defined mipmap level
    pub lastMipmapLevel: ::core::ffi::c_uint,
    /// First layer index
    pub firstLayer: ::core::ffi::c_uint,
    /// Last layer index
    pub lastLayer: ::core::ffi::c_uint,
    pub reserved: [::core::ffi::c_uint; 16usize],
}
/// Resource view descriptor
pub type HIP_RESOURCE_VIEW_DESC = HIP_RESOURCE_VIEW_DESC_st;
impl hipMemcpyKind {
    /// Host-to-Host Copy
    pub const hipMemcpyHostToHost: hipMemcpyKind = hipMemcpyKind(0);
    /// Host-to-Device Copy
    pub const hipMemcpyHostToDevice: hipMemcpyKind = hipMemcpyKind(1);
    /// Device-to-Host Copy
    pub const hipMemcpyDeviceToHost: hipMemcpyKind = hipMemcpyKind(2);
    /// Device-to-Device Copy
    pub const hipMemcpyDeviceToDevice: hipMemcpyKind = hipMemcpyKind(3);
    /// Runtime will automatically determine
    /// copy-kind based on virtual addresses.
    pub const hipMemcpyDefault: hipMemcpyKind = hipMemcpyKind(4);
    /// Device-to-Device Copy without using compute units
    pub const hipMemcpyDeviceToDeviceNoCU: hipMemcpyKind = hipMemcpyKind(1024);
}
#[repr(transparent)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipMemcpyKind(pub ::core::ffi::c_int);
/// HIP pithed pointer
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct hipPitchedPtr {
    /// Pointer to the allocated memory
    pub ptr: *mut ::core::ffi::c_void,
    /// Pitch in bytes
    pub pitch: usize,
    /// Logical size of the first dimension of allocation in elements
    pub xsize: usize,
    /// Logical size of the second dimension of allocation in elements
    pub ysize: usize,
}
/// HIP extent
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct hipExtent {
    pub width: usize,
    pub height: usize,
    pub depth: usize,
}
/// HIP position
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct hipPos {
    /// X coordinate
    pub x: usize,
    /// Y coordinate
    pub y: usize,
    /// Z coordinate
    pub z: usize,
}
/// HIP 3D memory copy parameters
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct hipMemcpy3DParms {
    /// Source array
    pub srcArray: hipArray_t,
    /// Source position
    pub srcPos: hipPos,
    /// Source pointer
    pub srcPtr: hipPitchedPtr,
    /// Destination array
    pub dstArray: hipArray_t,
    /// Destination position
    pub dstPos: hipPos,
    /// Destination pointer
    pub dstPtr: hipPitchedPtr,
    /// Extent of 3D memory copy
    pub extent: hipExtent,
    /// Kind of 3D memory copy
    pub kind: hipMemcpyKind,
}
/// HIP 3D memory copy
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct HIP_MEMCPY3D {
    /// Source X in bytes
    pub srcXInBytes: usize,
    /// Source Y
    pub srcY: usize,
    /// Source Z
    pub srcZ: usize,
    /// Source LOD
    pub srcLOD: usize,
    /// Source memory type
    pub srcMemoryType: hipMemoryType,
    /// Source host pointer
    pub srcHost: *const ::core::ffi::c_void,
    /// Source device
    pub srcDevice: hipDeviceptr_t,
    /// Source array
    pub srcArray: hipArray_t,
    /// Source pitch
    pub srcPitch: usize,
    /// Source height
    pub srcHeight: usize,
    /// Destination X in bytes
    pub dstXInBytes: usize,
    /// Destination Y
    pub dstY: usize,
    /// Destination Z
    pub dstZ: usize,
    /// Destination LOD
    pub dstLOD: usize,
    /// Destination memory type
    pub dstMemoryType: hipMemoryType,
    /// Destination host pointer
    pub dstHost: *mut ::core::ffi::c_void,
    /// Destination device
    pub dstDevice: hipDeviceptr_t,
    /// Destination array
    pub dstArray: hipArray_t,
    /// Destination pitch
    pub dstPitch: usize,
    /// Destination height
    pub dstHeight: usize,
    /// Width in bytes of 3D memory copy
    pub WidthInBytes: usize,
    /// Height in bytes of 3D memory copy
    pub Height: usize,
    /// Depth in bytes of 3D memory copy
    pub Depth: usize,
}
impl hipMemLocationType {
    pub const hipMemLocationTypeInvalid: hipMemLocationType = hipMemLocationType(0);
    pub const hipMemLocationTypeNone: hipMemLocationType = hipMemLocationType(0);
    /// Device location, thus it's HIP device ID
    pub const hipMemLocationTypeDevice: hipMemLocationType = hipMemLocationType(1);
    /// Host location, id is ignored
    pub const hipMemLocationTypeHost: hipMemLocationType = hipMemLocationType(2);
    /// Host NUMA node location, id is host NUMA node id
    pub const hipMemLocationTypeHostNuma: hipMemLocationType = hipMemLocationType(3);
    pub const hipMemLocationTypeHostNumaCurrent: hipMemLocationType = hipMemLocationType(4);
}
#[repr(transparent)]
/// Specifies the type of location
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipMemLocationType(pub ::core::ffi::c_int);
/// Specifies a memory location.
/// To specify a gpu, set type = @p hipMemLocationTypeDevice and set id = the gpu's device ID
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct hipMemLocation {
    /// Specifies the location type, which describes the meaning of id
    pub type_: hipMemLocationType,
    /// Identifier for the provided location type @p hipMemLocationType
    pub id: ::core::ffi::c_int,
}
impl hipMemcpyFlags {
    /// Default flag
    pub const hipMemcpyFlagDefault: hipMemcpyFlags = hipMemcpyFlags(0);
    /// Tries to overlap copy with compute work.
    pub const hipMemcpyFlagPreferOverlapWithCompute: hipMemcpyFlags = hipMemcpyFlags(1);
    /// Prefer copy engine over compute engine.
    pub const hipMemcpyFlagExtPreferCE: hipMemcpyFlags = hipMemcpyFlags(256);
    /// Swap contents of src and dst.
    pub const hipMemcpyFlagExtOpSwap: hipMemcpyFlags = hipMemcpyFlags(512);
    /// The src pointer holds the address of the real
    /// source pointer, read when the copy runs rather
    /// than when it is submitted.
    pub const hipMemcpyFlagExtOpIndirectSrc: hipMemcpyFlags = hipMemcpyFlags(1024);
    /// Same as IndirectSrc, but for the dst pointer.
    pub const hipMemcpyFlagExtOpIndirectDst: hipMemcpyFlags = hipMemcpyFlags(2048);
    /// Prefer compute engine over copy engine.
    /// Linear copies only.
    /// hipExtMemcpyBatchAsync only.
    pub const hipMemcpyFlagExtPreferComputeEngine: hipMemcpyFlags = hipMemcpyFlags(4096);
    /// Prefer issuing each copy individually.
    /// hipExtMemcpyBatchAsync only.
    pub const hipMemcpyFlagExtPreferLinear: hipMemcpyFlags = hipMemcpyFlags(8192);
    /// Prefer one broadcast for copies with the same
    /// src and size. Linear copies only.
    /// hipExtMemcpyBatchAsync only.
    pub const hipMemcpyFlagExtPreferBroadcast: hipMemcpyFlags = hipMemcpyFlags(16384);
}
#[repr(transparent)]
/// Flags to specify for copies within a batch. Used with hipMemcpyBatchAsync
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipMemcpyFlags(pub ::core::ffi::c_int);
impl hipExtMemcpyWaitOp {
    /// No wait; addr must be NULL
    pub const hipExtMemcpyWaitNone: hipExtMemcpyWaitOp = hipExtMemcpyWaitOp(0);
    /// *addr <  value
    pub const hipExtMemcpyWaitLt: hipExtMemcpyWaitOp = hipExtMemcpyWaitOp(1);
    /// *addr <= value
    pub const hipExtMemcpyWaitLe: hipExtMemcpyWaitOp = hipExtMemcpyWaitOp(2);
    /// *addr == value
    pub const hipExtMemcpyWaitEq: hipExtMemcpyWaitOp = hipExtMemcpyWaitOp(3);
    /// *addr != value
    pub const hipExtMemcpyWaitNe: hipExtMemcpyWaitOp = hipExtMemcpyWaitOp(4);
    /// *addr >= value
    pub const hipExtMemcpyWaitGe: hipExtMemcpyWaitOp = hipExtMemcpyWaitOp(5);
    /// *addr >  value
    pub const hipExtMemcpyWaitGt: hipExtMemcpyWaitOp = hipExtMemcpyWaitOp(6);
}
#[repr(transparent)]
/// Comparison function for a per-entry wait in hipExtMemcpyBatchAsync.
/// Numbered to match the underlying HSA wait function.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipExtMemcpyWaitOp(pub ::core::ffi::c_int);
/// Per-entry wait condition for hipExtMemcpyBatchAsync. Reserved for future use;
/// layout may change before support is enabled.
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct hipExtMemcpyWait {
    /// GPU address to poll; NULL iff compareOp is None
    pub addr: *mut ::core::ffi::c_void,
    /// Reference value for comparison
    pub value: u64,
    /// AND mask applied before comparison (0 = full 64-bit word)
    pub mask: u64,
    /// Comparison function; see hipExtMemcpyWaitOp
    pub compareOp: u32,
    /// Reserved; must be 0
    pub reserved0: u32,
    /// Reserved; must be 0 (future use)
    pub reserved: [u64; 4usize],
}
impl hipExtMemcpySignalOp {
    /// No signal; addr must be NULL
    pub const hipExtMemcpySignalNone: hipExtMemcpySignalOp = hipExtMemcpySignalOp(0);
    /// *addr  = data
    pub const hipExtMemcpySignalWrite: hipExtMemcpySignalOp = hipExtMemcpySignalOp(1);
    /// *addr += data
    pub const hipExtMemcpySignalAdd: hipExtMemcpySignalOp = hipExtMemcpySignalOp(2);
    /// *addr -= data
    pub const hipExtMemcpySignalSub: hipExtMemcpySignalOp = hipExtMemcpySignalOp(3);
}
#[repr(transparent)]
/// Atomic operation for a per-entry signal in hipExtMemcpyBatchAsync.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipExtMemcpySignalOp(pub ::core::ffi::c_int);
/// Per-entry signal-after-copy for hipExtMemcpyBatchAsync. Reserved for future use;
/// layout may change before support is enabled.
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct hipExtMemcpySignal {
    /// GPU address to signal; NULL iff signalOp is None
    pub addr: *mut ::core::ffi::c_void,
    /// Data value for the atomic operation
    pub data: u64,
    /// Atomic operation; see hipExtMemcpySignalOp
    pub signalOp: u32,
    /// Reserved; must be 0
    pub reserved0: u32,
    /// Reserved; must be 0 (future use)
    pub reserved: [u64; 5usize],
}
impl hipMemcpySrcAccessOrder {
    /// Default Invalid.
    pub const hipMemcpySrcAccessOrderInvalid: hipMemcpySrcAccessOrder = hipMemcpySrcAccessOrder(0);
    /// Access to source pointer must be in stream order.
    pub const hipMemcpySrcAccessOrderStream: hipMemcpySrcAccessOrder = hipMemcpySrcAccessOrder(1);
    pub const hipMemcpySrcAccessOrderDuringApiCall: hipMemcpySrcAccessOrder =
        hipMemcpySrcAccessOrder(2);
    pub const hipMemcpySrcAccessOrderAny: hipMemcpySrcAccessOrder = hipMemcpySrcAccessOrder(3);
    pub const hipMemcpySrcAccessOrderMax: hipMemcpySrcAccessOrder =
        hipMemcpySrcAccessOrder(2147483647);
}
#[repr(transparent)]
/// Flags to specify order in which source pointer is accessed by Batch memcpy
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipMemcpySrcAccessOrder(pub ::core::ffi::c_int);
/// Attributes for copies within a batch.
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct hipMemcpyAttributes {
    /// Source access ordering to be observed for copies with this attribute.
    pub srcAccessOrder: hipMemcpySrcAccessOrder,
    /// Location hint for src operand.
    pub srcLocHint: hipMemLocation,
    /// Location hint for destination operand.
    pub dstLocHint: hipMemLocation,
    /// Additional Flags for copies. See hipMemcpyFlags.
    pub flags: ::core::ffi::c_uint,
}
/// Attributes for copies within a batch submitted through hipExtMemcpyBatchAsync.
/// hipMemcpyAttributes plus a reserved tail; do not cast between the two.
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct hipExtMemcpyAttributes {
    /// Source access ordering; see hipMemcpySrcAccessOrder.
    pub srcAccessOrder: hipMemcpySrcAccessOrder,
    /// Location hint for src operand.
    pub srcLocHint: hipMemLocation,
    /// Location hint for destination operand.
    pub dstLocHint: hipMemLocation,
    /// Op selection and hints; see hipMemcpyFlags.
    pub flags: ::core::ffi::c_uint,
    /// Reserved; must be 0 (future use).
    pub reserved: [u32; 8usize],
}
impl hipMemcpy3DOperandType {
    /// Mempcy operand is a valid pointer.
    pub const hipMemcpyOperandTypePointer: hipMemcpy3DOperandType = hipMemcpy3DOperandType(1);
    /// Memcpy operand is a valid hipArray.
    pub const hipMemcpyOperandTypeArray: hipMemcpy3DOperandType = hipMemcpy3DOperandType(2);
    pub const hipMemcpyOperandTypeMax: hipMemcpy3DOperandType = hipMemcpy3DOperandType(2147483647);
}
#[repr(transparent)]
/// Operand types for individual copies within a batch
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipMemcpy3DOperandType(pub ::core::ffi::c_int);
/// Struct representing offset into a [`hipArray_t`] in elements.
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct hipOffset3D {
    pub x: usize,
    pub y: usize,
    pub z: usize,
}
/// Struct representing an operand for copy with hipMemcpy3DBatchAsync.
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Copy, Clone)]
pub struct hipMemcpy3DOperand {
    pub type_: hipMemcpy3DOperandType,
    pub op: hipMemcpy3DOperand__bindgen_ty_1,
}
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Copy, Clone)]
pub union hipMemcpy3DOperand__bindgen_ty_1 {
    pub ptr: hipMemcpy3DOperand__bindgen_ty_1__bindgen_ty_1,
    pub array: hipMemcpy3DOperand__bindgen_ty_1__bindgen_ty_2,
}
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct hipMemcpy3DOperand__bindgen_ty_1__bindgen_ty_1 {
    pub ptr: *mut ::core::ffi::c_void,
    /// Length of each row in elements.
    pub rowLength: usize,
    /// Height of each layer in elements.
    pub layerHeight: usize,
    /// Location Hint for the operand.
    pub locHint: hipMemLocation,
}
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct hipMemcpy3DOperand__bindgen_ty_1__bindgen_ty_2 {
    /// Array struct for hipMemcpyOperandTypeArray.
    pub array: hipArray_t,
    /// Offset into array in elements.
    pub offset: hipOffset3D,
}
/// HIP 3D Batch Op
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Copy, Clone)]
pub struct hipMemcpy3DBatchOp {
    pub src: hipMemcpy3DOperand,
    pub dst: hipMemcpy3DOperand,
    pub extent: hipExtent,
    pub srcAccessOrder: hipMemcpySrcAccessOrder,
    pub flags: ::core::ffi::c_uint,
}
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct hipMemcpy3DPeerParms {
    /// Source memory address
    pub srcArray: hipArray_t,
    /// Source position offset
    pub srcPos: hipPos,
    /// Pitched source memory address
    pub srcPtr: hipPitchedPtr,
    /// Source device
    pub srcDevice: ::core::ffi::c_int,
    /// Destination memory address
    pub dstArray: hipArray_t,
    /// Destination position offset
    pub dstPos: hipPos,
    /// Pitched destination memory address
    pub dstPtr: hipPitchedPtr,
    /// Destination device
    pub dstDevice: ::core::ffi::c_int,
    /// Requested memory copy size
    pub extent: hipExtent,
}
impl hipFunction_attribute {
    /// The maximum number of threads per block. Depends
    /// on function and device.
    pub const HIP_FUNC_ATTRIBUTE_MAX_THREADS_PER_BLOCK: hipFunction_attribute =
        hipFunction_attribute(0);
    /// The statically allocated shared memory size in bytes
    /// per block required by the function.
    pub const HIP_FUNC_ATTRIBUTE_SHARED_SIZE_BYTES: hipFunction_attribute =
        hipFunction_attribute(1);
    /// The user-allocated constant memory by the function in
    /// bytes.
    pub const HIP_FUNC_ATTRIBUTE_CONST_SIZE_BYTES: hipFunction_attribute = hipFunction_attribute(2);
    /// The local memory usage of each thread by this function
    /// in bytes.
    pub const HIP_FUNC_ATTRIBUTE_LOCAL_SIZE_BYTES: hipFunction_attribute = hipFunction_attribute(3);
    /// The number of registers used by each thread of this function.
    pub const HIP_FUNC_ATTRIBUTE_NUM_REGS: hipFunction_attribute = hipFunction_attribute(4);
    /// PTX version
    pub const HIP_FUNC_ATTRIBUTE_PTX_VERSION: hipFunction_attribute = hipFunction_attribute(5);
    /// Binary version
    pub const HIP_FUNC_ATTRIBUTE_BINARY_VERSION: hipFunction_attribute = hipFunction_attribute(6);
    /// Cache mode
    pub const HIP_FUNC_ATTRIBUTE_CACHE_MODE_CA: hipFunction_attribute = hipFunction_attribute(7);
    /// The maximum dynamic shared memory per
    /// block for this function in bytes.
    pub const HIP_FUNC_ATTRIBUTE_MAX_DYNAMIC_SHARED_SIZE_BYTES: hipFunction_attribute =
        hipFunction_attribute(8);
    /// The shared memory carveout preference
    /// in percent of the maximum shared
    /// memory.
    pub const HIP_FUNC_ATTRIBUTE_PREFERRED_SHARED_MEMORY_CARVEOUT: hipFunction_attribute =
        hipFunction_attribute(9);
    /// the kernel must launch with a valid cluster size specified.
    pub const HIP_FUNC_ATTRIBUTE_CLUSTER_DIM_MUST_BE_SET: hipFunction_attribute =
        hipFunction_attribute(10);
    /// The required cluster width in blocks
    pub const HIP_FUNC_ATTRIBUTE_REQUIRED_CLUSTER_WIDTH: hipFunction_attribute =
        hipFunction_attribute(11);
    /// The required cluster height in blocks
    pub const HIP_FUNC_ATTRIBUTE_REQUIRED_CLUSTER_HEIGHT: hipFunction_attribute =
        hipFunction_attribute(12);
    /// The required cluster depth in blocks
    pub const HIP_FUNC_ATTRIBUTE_REQUIRED_CLUSTER_DEPTH: hipFunction_attribute =
        hipFunction_attribute(13);
    /// Is the function allowed to launch with non-portable cluster size.
    pub const HIP_FUNC_ATTRIBUTE_NON_PORTABLE_CLUSTER_SIZE_ALLOWED: hipFunction_attribute =
        hipFunction_attribute(14);
    /// The block scheduling policy of a function.
    pub const HIP_FUNC_ATTRIBUTE_CLUSTER_SCHEDULING_POLICY_PREFERENCE: hipFunction_attribute =
        hipFunction_attribute(15);
    pub const HIP_FUNC_ATTRIBUTE_MAX: hipFunction_attribute = hipFunction_attribute(16);
}
#[repr(transparent)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipFunction_attribute(pub ::core::ffi::c_int);
impl hipPointer_attribute {
    /// The context on which a pointer was allocated
    /// @warning This attribute is not supported in HIP
    pub const HIP_POINTER_ATTRIBUTE_CONTEXT: hipPointer_attribute = hipPointer_attribute(1);
    /// memory type describing the location of a pointer
    pub const HIP_POINTER_ATTRIBUTE_MEMORY_TYPE: hipPointer_attribute = hipPointer_attribute(2);
    /// address at which the pointer is allocated on the
    /// device
    pub const HIP_POINTER_ATTRIBUTE_DEVICE_POINTER: hipPointer_attribute = hipPointer_attribute(3);
    /// address at which the pointer is allocated on the host
    pub const HIP_POINTER_ATTRIBUTE_HOST_POINTER: hipPointer_attribute = hipPointer_attribute(4);
    /// A pair of tokens for use with Linux kernel interface
    /// @warning This attribute is not supported in HIP
    pub const HIP_POINTER_ATTRIBUTE_P2P_TOKENS: hipPointer_attribute = hipPointer_attribute(5);
    /// Synchronize every synchronous memory operation
    /// initiated on this region
    pub const HIP_POINTER_ATTRIBUTE_SYNC_MEMOPS: hipPointer_attribute = hipPointer_attribute(6);
    /// Unique ID for an allocated memory region
    pub const HIP_POINTER_ATTRIBUTE_BUFFER_ID: hipPointer_attribute = hipPointer_attribute(7);
    /// Indicates if the pointer points to managed memory
    pub const HIP_POINTER_ATTRIBUTE_IS_MANAGED: hipPointer_attribute = hipPointer_attribute(8);
    /// device ordinal of a device on which a pointer
    /// was allocated or registered
    pub const HIP_POINTER_ATTRIBUTE_DEVICE_ORDINAL: hipPointer_attribute = hipPointer_attribute(9);
    /// if this pointer maps to an allocation
    /// that is suitable for hipIpcGetMemHandle
    /// @warning This attribute is not supported in
    /// HIP
    pub const HIP_POINTER_ATTRIBUTE_IS_LEGACY_HIP_IPC_CAPABLE: hipPointer_attribute =
        hipPointer_attribute(10);
    /// Starting address for this requested pointer
    pub const HIP_POINTER_ATTRIBUTE_RANGE_START_ADDR: hipPointer_attribute =
        hipPointer_attribute(11);
    /// Size of the address range for this requested pointer
    pub const HIP_POINTER_ATTRIBUTE_RANGE_SIZE: hipPointer_attribute = hipPointer_attribute(12);
    /// tells if this pointer is in a valid address range
    /// that is mapped to a backing allocation
    pub const HIP_POINTER_ATTRIBUTE_MAPPED: hipPointer_attribute = hipPointer_attribute(13);
    /// Bitmask of allowed hipmemAllocationHandleType
    /// for this allocation @warning This attribute is
    /// not supported in HIP
    pub const HIP_POINTER_ATTRIBUTE_ALLOWED_HANDLE_TYPES: hipPointer_attribute =
        hipPointer_attribute(14);
    /// returns if the memory referenced by
    /// this pointer can be used with the
    /// GPUDirect RDMA API
    /// @warning This attribute is not supported
    /// in HIP
    pub const HIP_POINTER_ATTRIBUTE_IS_GPU_DIRECT_RDMA_CAPABLE: hipPointer_attribute =
        hipPointer_attribute(15);
    /// Returns the access flags the device associated with
    /// for the corresponding memory referenced by the ptr
    pub const HIP_POINTER_ATTRIBUTE_ACCESS_FLAGS: hipPointer_attribute = hipPointer_attribute(16);
    /// Returns the mempool handle for the allocation if
    /// it was allocated from a mempool
    /// @warning This attribute is not supported in HIP
    pub const HIP_POINTER_ATTRIBUTE_MEMPOOL_HANDLE: hipPointer_attribute = hipPointer_attribute(17);
}
#[repr(transparent)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipPointer_attribute(pub ::core::ffi::c_int);
/// An opaque value that represents a hip texture object
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug)]
pub struct __hip_texture {
    _unused: [u8; 0],
}
pub type hipTextureObject_t = *mut __hip_texture;
impl hipTextureAddressMode {
    pub const hipAddressModeWrap: hipTextureAddressMode = hipTextureAddressMode(0);
    pub const hipAddressModeClamp: hipTextureAddressMode = hipTextureAddressMode(1);
    pub const hipAddressModeMirror: hipTextureAddressMode = hipTextureAddressMode(2);
    pub const hipAddressModeBorder: hipTextureAddressMode = hipTextureAddressMode(3);
}
#[repr(transparent)]
/// hip texture address modes
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipTextureAddressMode(pub ::core::ffi::c_int);
impl hipTextureFilterMode {
    pub const hipFilterModePoint: hipTextureFilterMode = hipTextureFilterMode(0);
    pub const hipFilterModeLinear: hipTextureFilterMode = hipTextureFilterMode(1);
}
#[repr(transparent)]
/// hip texture filter modes
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipTextureFilterMode(pub ::core::ffi::c_int);
impl hipTextureReadMode {
    pub const hipReadModeElementType: hipTextureReadMode = hipTextureReadMode(0);
    pub const hipReadModeNormalizedFloat: hipTextureReadMode = hipTextureReadMode(1);
}
#[repr(transparent)]
/// hip texture read modes
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipTextureReadMode(pub ::core::ffi::c_int);
/// hip texture reference
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct textureReference {
    pub normalized: ::core::ffi::c_int,
    pub readMode: hipTextureReadMode,
    pub filterMode: hipTextureFilterMode,
    pub addressMode: [hipTextureAddressMode; 3usize],
    pub channelDesc: hipChannelFormatDesc,
    pub sRGB: ::core::ffi::c_int,
    pub maxAnisotropy: ::core::ffi::c_uint,
    pub mipmapFilterMode: hipTextureFilterMode,
    pub mipmapLevelBias: f32,
    pub minMipmapLevelClamp: f32,
    pub maxMipmapLevelClamp: f32,
    pub textureObject: hipTextureObject_t,
    pub numChannels: ::core::ffi::c_int,
    pub format: hipArray_Format,
}
/// hip texture descriptor
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct hipTextureDesc {
    pub addressMode: [hipTextureAddressMode; 3usize],
    pub filterMode: hipTextureFilterMode,
    pub readMode: hipTextureReadMode,
    pub sRGB: ::core::ffi::c_int,
    pub borderColor: [f32; 4usize],
    pub normalizedCoords: ::core::ffi::c_int,
    pub maxAnisotropy: ::core::ffi::c_uint,
    pub mipmapFilterMode: hipTextureFilterMode,
    pub mipmapLevelBias: f32,
    pub minMipmapLevelClamp: f32,
    pub maxMipmapLevelClamp: f32,
}
pub type hipTexRef = *mut textureReference;
/// An opaque value that represents a hip surface object
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug)]
pub struct __hip_surface {
    _unused: [u8; 0],
}
pub type hipSurfaceObject_t = *mut __hip_surface;
impl hipSurfaceBoundaryMode {
    pub const hipBoundaryModeZero: hipSurfaceBoundaryMode = hipSurfaceBoundaryMode(0);
    pub const hipBoundaryModeTrap: hipSurfaceBoundaryMode = hipSurfaceBoundaryMode(1);
    pub const hipBoundaryModeClamp: hipSurfaceBoundaryMode = hipSurfaceBoundaryMode(2);
}
/// hip surface reference
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct surfaceReference {
    pub surfaceObject: hipSurfaceObject_t,
}
#[repr(transparent)]
/// hip surface boundary modes
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipSurfaceBoundaryMode(pub ::core::ffi::c_int);
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug)]
pub struct ihipCtx_t {
    _unused: [u8; 0],
}
pub type hipCtx_t = *mut ihipCtx_t;
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug)]
pub struct ihipExecutionCtx_t {
    _unused: [u8; 0],
}
pub type hipExecutionCtx_t = *mut ihipExecutionCtx_t;
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug)]
pub struct ihipDevResourceDesc_t {
    _unused: [u8; 0],
}
pub type hipDevResourceDesc_t = *mut ihipDevResourceDesc_t;
impl hipDevResourceType {
    pub const hipDevResourceTypeInvalid: hipDevResourceType = hipDevResourceType(0);
    pub const hipDevResourceTypeSm: hipDevResourceType = hipDevResourceType(1);
    pub const hipDevResourceTypeWorkqueueConfig: hipDevResourceType = hipDevResourceType(1000);
    pub const hipDevResourceTypeWorkqueue: hipDevResourceType = hipDevResourceType(10000);
}
#[repr(transparent)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipDevResourceType(pub ::core::ffi::c_int);
impl hipDevSmResourceGroup_flags {
    pub const hipDevSmResourceGroupDefault: hipDevSmResourceGroup_flags =
        hipDevSmResourceGroup_flags(0);
    pub const hipDevSmResourceGroupBackfill: hipDevSmResourceGroup_flags =
        hipDevSmResourceGroup_flags(1);
}
#[repr(transparent)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipDevSmResourceGroup_flags(pub ::core::ffi::c_int);
impl hipDevSmResourceSplitByCount_flags {
    pub const hipDevSmResourceSplitIgnoreSmCoscheduling: hipDevSmResourceSplitByCount_flags =
        hipDevSmResourceSplitByCount_flags(1);
    pub const hipDevSmResourceSplitMaxPotentialClusterSize: hipDevSmResourceSplitByCount_flags =
        hipDevSmResourceSplitByCount_flags(2);
}
#[repr(transparent)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipDevSmResourceSplitByCount_flags(pub ::core::ffi::c_int);
impl hipDevWorkqueueConfigScope {
    pub const hipDevWorkqueueConfigScopeDeviceCtx: hipDevWorkqueueConfigScope =
        hipDevWorkqueueConfigScope(0);
    pub const hipDevWorkqueueConfigScopeGreenCtxBalanced: hipDevWorkqueueConfigScope =
        hipDevWorkqueueConfigScope(1);
}
#[repr(transparent)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipDevWorkqueueConfigScope(pub ::core::ffi::c_int);
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct hipDevSmResource {
    pub smCount: ::core::ffi::c_uint,
    pub minSmPartitionSize: ::core::ffi::c_uint,
    pub smCoscheduledAlignment: ::core::ffi::c_uint,
    pub flags: ::core::ffi::c_uint,
}
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct hipDevWorkqueueConfigResource {
    pub device: ::core::ffi::c_int,
    pub wqConcurrencyLimit: ::core::ffi::c_uint,
    pub sharingScope: hipDevWorkqueueConfigScope,
}
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct hipDevWorkqueueResource {
    pub reserved: [::core::ffi::c_uchar; 40usize],
}
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Copy, Clone)]
pub struct hipDevResource_st {
    pub type_: hipDevResourceType,
    pub _internal_padding: [::core::ffi::c_uchar; 92usize],
    pub __bindgen_anon_1: hipDevResource_st__bindgen_ty_1,
    pub nextResource: *mut hipDevResource_st,
}
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Copy, Clone)]
pub union hipDevResource_st__bindgen_ty_1 {
    pub sm: hipDevSmResource,
    pub wqConfig: hipDevWorkqueueConfigResource,
    pub wq: hipDevWorkqueueResource,
    pub _oversize: [::core::ffi::c_uchar; 40usize],
}
pub type hipDevResource = hipDevResource_st;
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct hipDevSmResourceGroupParams_st {
    pub smCount: ::core::ffi::c_uint,
    pub coscheduledSmCount: ::core::ffi::c_uint,
    pub preferredCoscheduledSmCount: ::core::ffi::c_uint,
    pub flags: ::core::ffi::c_uint,
    pub reserved: [::core::ffi::c_uint; 12usize],
}
pub type hipDevSmResourceGroupParams = hipDevSmResourceGroupParams_st;
pub type hipDevice_t = ::core::ffi::c_int;
impl hipDeviceP2PAttr {
    pub const hipDevP2PAttrPerformanceRank: hipDeviceP2PAttr = hipDeviceP2PAttr(0);
    pub const hipDevP2PAttrAccessSupported: hipDeviceP2PAttr = hipDeviceP2PAttr(1);
    pub const hipDevP2PAttrNativeAtomicSupported: hipDeviceP2PAttr = hipDeviceP2PAttr(2);
    pub const hipDevP2PAttrHipArrayAccessSupported: hipDeviceP2PAttr = hipDeviceP2PAttr(3);
}
#[repr(transparent)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipDeviceP2PAttr(pub ::core::ffi::c_int);
impl hipDriverEntryPointQueryResult {
    pub const hipDriverEntryPointSuccess: hipDriverEntryPointQueryResult =
        hipDriverEntryPointQueryResult(0);
    pub const hipDriverEntryPointSymbolNotFound: hipDriverEntryPointQueryResult =
        hipDriverEntryPointQueryResult(1);
    pub const hipDriverEntryPointVersionNotSufficent: hipDriverEntryPointQueryResult =
        hipDriverEntryPointQueryResult(2);
}
#[repr(transparent)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipDriverEntryPointQueryResult(pub ::core::ffi::c_int);
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug)]
pub struct ihipStream_t {
    _unused: [u8; 0],
}
pub type hipStream_t = *mut ihipStream_t;
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct hipIpcMemHandle_st {
    pub reserved: [::core::ffi::c_char; 64usize],
}
pub type hipIpcMemHandle_t = hipIpcMemHandle_st;
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct hipIpcEventHandle_st {
    pub reserved: [::core::ffi::c_char; 64usize],
}
pub type hipIpcEventHandle_t = hipIpcEventHandle_st;
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct hipMemFabricHandle_st {
    pub data: [::core::ffi::c_uchar; 64usize],
}
pub type hipMemFabricHandle_t = hipMemFabricHandle_st;
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug)]
pub struct ihipModule_t {
    _unused: [u8; 0],
}
pub type hipModule_t = *mut ihipModule_t;
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug)]
pub struct ihipModuleSymbol_t {
    _unused: [u8; 0],
}
pub type hipFunction_t = *mut ihipModuleSymbol_t;
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug)]
pub struct ihipLinkState_t {
    _unused: [u8; 0],
}
pub type hipLinkState_t = *mut ihipLinkState_t;
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug)]
pub struct ihipLibrary_t {
    _unused: [u8; 0],
}
pub type hipLibrary_t = *mut ihipLibrary_t;
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug)]
pub struct ihipKernel_t {
    _unused: [u8; 0],
}
pub type hipKernel_t = *mut ihipKernel_t;
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug)]
pub struct ihipMemPoolHandle_t {
    _unused: [u8; 0],
}
/// HIP memory pool
pub type hipMemPool_t = *mut ihipMemPoolHandle_t;
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct hipFuncAttributes {
    pub binaryVersion: ::core::ffi::c_int,
    pub cacheModeCA: ::core::ffi::c_int,
    pub constSizeBytes: usize,
    pub localSizeBytes: usize,
    pub maxDynamicSharedSizeBytes: ::core::ffi::c_int,
    pub maxThreadsPerBlock: ::core::ffi::c_int,
    pub numRegs: ::core::ffi::c_int,
    pub preferredShmemCarveout: ::core::ffi::c_int,
    pub ptxVersion: ::core::ffi::c_int,
    pub sharedSizeBytes: usize,
}
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug)]
pub struct ihipEvent_t {
    _unused: [u8; 0],
}
pub type hipEvent_t = *mut ihipEvent_t;
impl hipLimit_t {
    /// Limit of stack size in bytes on the current device, per
    /// thread. The size is in units of 256 dwords, up to the
    /// limit of (128K - 16)
    pub const hipLimitStackSize: hipLimit_t = hipLimit_t(0);
    /// Size limit in bytes of fifo used by printf call on the
    /// device. Currently not supported
    pub const hipLimitPrintfFifoSize: hipLimit_t = hipLimit_t(1);
    /// Limit of heap size in bytes on the current device, should
    /// be less than the global memory size on the device
    pub const hipLimitMallocHeapSize: hipLimit_t = hipLimit_t(2);
    /// Requested persisting L2 cache size in bytes for the
    /// current device. This size can be set to a value up to
    /// persistingL2CacheMaxSize reported in hipDeviceProp_t.
    pub const hipLimitPersistingL2CacheSize: hipLimit_t = hipLimit_t(3);
    /// Minimum allowed value in bytes for scratch limit on this
    /// device. Valid only on Rocm device. This is read only.
    pub const hipExtLimitScratchMin: hipLimit_t = hipLimit_t(4096);
    /// Maximum allowed value in bytes for scratch limit on this
    /// device. Valid only on Rocm device. This is read only.
    pub const hipExtLimitScratchMax: hipLimit_t = hipLimit_t(4097);
    /// Current scratch limit threshold in bytes on this
    /// device. Must be between hipExtLimitScratchMin and
    /// hipExtLimitScratchMaxValid values. Valid only on Rocm
    /// device. This can be modified.
    pub const hipExtLimitScratchCurrent: hipLimit_t = hipLimit_t(4098);
    /// Supported limit range
    pub const hipLimitRange: hipLimit_t = hipLimit_t(4099);
}
#[repr(transparent)]
/// hipLimit
/// @note In HIP device limit-related APIs, any input limit value other than those defined in the
/// enum is treated as \"UnsupportedLimit\" by default.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipLimit_t(pub ::core::ffi::c_int);
impl hipStreamBatchMemOpType {
    pub const hipStreamMemOpWaitValue32: hipStreamBatchMemOpType = hipStreamBatchMemOpType(1);
    pub const hipStreamMemOpWriteValue32: hipStreamBatchMemOpType = hipStreamBatchMemOpType(2);
    pub const hipStreamMemOpWaitValue64: hipStreamBatchMemOpType = hipStreamBatchMemOpType(4);
    pub const hipStreamMemOpWriteValue64: hipStreamBatchMemOpType = hipStreamBatchMemOpType(5);
    /// Currently not supported
    pub const hipStreamMemOpBarrier: hipStreamBatchMemOpType = hipStreamBatchMemOpType(6);
    /// Currently not supported
    pub const hipStreamMemOpFlushRemoteWrites: hipStreamBatchMemOpType = hipStreamBatchMemOpType(3);
}
#[repr(transparent)]
/// Operations for hipStreamBatchMemOp
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipStreamBatchMemOpType(pub ::core::ffi::c_int);
/// Union representing batch memory operation parameters for HIP streams.
/// hipStreamBatchMemOpParams is used to specify the parameters for batch memory
/// operations in a HIP stream. This union supports various operations including
/// waiting for a specific value, writing a value, and different flags for wait conditions.
///
/// The union includes fields for different types of operations defined in the
/// enum hipStreamBatchMemOpType:
/// - `hipStreamMemOpWaitValue32`:  Wait for a 32-bit value.
/// - `hipStreamMemOpWriteValue32`: Write a 32-bit value.
/// - `hipStreamMemOpWaitValue64`:  Wait for a 64-bit value.
/// - `hipStreamMemOpWriteValue64`: Write a 64-bit value.
///
/// Each operation type includes an address, the value to wait for or write, flags, and an
/// optional alias that is not relevant on AMD GPUs. Flags can be used to specify different
/// wait conditions such as equality, bitwise AND, greater than or equal, and bitwise NOR.
///
/// Example usage:
/// ```c
/// hipStreamBatchMemOpParams myArray[2];
/// myArray[0].operation = hipStreamMemOpWaitValue32;
/// myArray[0].waitValue.address = waitAddr1;
/// myArray[0].waitValue.value = 0x1;
/// myArray[0].waitValue.flags = CU_STREAM_WAIT_VALUE_EQ;
/// myArray[1].operation = hipStreamMemOpWriteValue32;
/// myArray[1].writeValue.address = writeAddr1;
/// myArray[1].writeValue.value = 0x1;
/// myArray[1].writeValue.flags = 0x0;
/// result = hipStreamBatchMemOp(stream, 2, myArray, 0);
/// ```
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Copy, Clone)]
pub union hipStreamBatchMemOpParams_union {
    pub operation: hipStreamBatchMemOpType,
    pub waitValue: hipStreamBatchMemOpParams_union_hipStreamMemOpWaitValueParams_t,
    pub writeValue: hipStreamBatchMemOpParams_union_hipStreamMemOpWriteValueParams_t,
    /// Currently not supported on AMD
    pub flushRemoteWrites: hipStreamBatchMemOpParams_union_hipStreamMemOpFlushRemoteWritesParams_t,
    /// Currently not supported on AMD
    pub memoryBarrier: hipStreamBatchMemOpParams_union_hipStreamMemOpMemoryBarrierParams_t,
    pub pad: [u64; 6usize],
}
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Copy, Clone)]
pub struct hipStreamBatchMemOpParams_union_hipStreamMemOpWaitValueParams_t {
    pub operation: hipStreamBatchMemOpType,
    pub address: hipDeviceptr_t,
    pub __bindgen_anon_1:
        hipStreamBatchMemOpParams_union_hipStreamMemOpWaitValueParams_t__bindgen_ty_1,
    pub flags: ::core::ffi::c_uint,
    /// Not valid for AMD backend. Initial value is unimportant
    pub alias: hipDeviceptr_t,
}
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Copy, Clone)]
pub union hipStreamBatchMemOpParams_union_hipStreamMemOpWaitValueParams_t__bindgen_ty_1 {
    pub value: u32,
    pub value64: u64,
}
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Copy, Clone)]
pub struct hipStreamBatchMemOpParams_union_hipStreamMemOpWriteValueParams_t {
    pub operation: hipStreamBatchMemOpType,
    pub address: hipDeviceptr_t,
    pub __bindgen_anon_1:
        hipStreamBatchMemOpParams_union_hipStreamMemOpWriteValueParams_t__bindgen_ty_1,
    pub flags: ::core::ffi::c_uint,
    /// Not valid for AMD backend. Initial value is unimportant
    pub alias: hipDeviceptr_t,
}
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Copy, Clone)]
pub union hipStreamBatchMemOpParams_union_hipStreamMemOpWriteValueParams_t__bindgen_ty_1 {
    pub value: u32,
    pub value64: u64,
}
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct hipStreamBatchMemOpParams_union_hipStreamMemOpFlushRemoteWritesParams_t {
    pub operation: hipStreamBatchMemOpType,
    pub flags: ::core::ffi::c_uint,
}
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct hipStreamBatchMemOpParams_union_hipStreamMemOpMemoryBarrierParams_t {
    pub operation: hipStreamBatchMemOpType,
    pub flags: ::core::ffi::c_uint,
}
/// Union representing batch memory operation parameters for HIP streams.
/// `hipStreamBatchMemOpParams` is used to specify the parameters for batch memory
/// operations in a HIP stream. This union supports various operations including
/// waiting for a specific value, writing a value, and different flags for wait conditions.
///
/// The union includes fields for different types of operations defined in the
/// enum hipStreamBatchMemOpType:
/// - `hipStreamMemOpWaitValue32`:  Wait for a 32-bit value.
/// - `hipStreamMemOpWriteValue32`: Write a 32-bit value.
/// - `hipStreamMemOpWaitValue64`:  Wait for a 64-bit value.
/// - `hipStreamMemOpWriteValue64`: Write a 64-bit value.
///
/// Each operation type includes an address, the value to wait for or write, flags, and an
/// optional alias that is not relevant on AMD GPUs. Flags can be used to specify different
/// wait conditions such as equality, bitwise AND, greater than or equal, and bitwise NOR.
///
/// Example usage:
/// ```c
/// hipStreamBatchMemOpParams myArray[2];
/// myArray[0].operation = hipStreamMemOpWaitValue32;
/// myArray[0].waitValue.address = waitAddr1;
/// myArray[0].waitValue.value = 0x1;
/// myArray[0].waitValue.flags = CU_STREAM_WAIT_VALUE_EQ;
/// myArray[1].operation = hipStreamMemOpWriteValue32;
/// myArray[1].writeValue.address = writeAddr1;
/// myArray[1].writeValue.value = 0x1;
/// myArray[1].writeValue.flags = 0x0;
/// result = hipStreamBatchMemOp(stream, 2, myArray, 0);
/// ```
pub type hipStreamBatchMemOpParams = hipStreamBatchMemOpParams_union;
/// Structure representing node parameters for batch memory operations in HIP graphs.
/// hipBatchMemOpNodeParams is used to specify the parameters for batch memory
/// operations in HIP graphs. This struct includes the context to use for the operations, the
/// number of operations, and an array of `hipStreamBatchMemOpParams` that describe the operations.
///
/// The structure includes the following fields:
/// - `ctx`: The HIP context to use for the operations.
/// - `count`: The number of operations in the `paramArray`.
/// - `paramArray`: A pointer to an array of `hipStreamBatchMemOpParams`.
/// - `flags`: Flags to control the node.
///
/// Example usage:
/// ```c
/// hipBatchMemOpNodeParams nodeParams;
/// nodeParams.ctx = context;
/// nodeParams.count = ARRAY_SIZE;
/// nodeParams.paramArray = myArray;
/// nodeParams.flags = 0;
/// Pass nodeParams to a HIP graph APIs hipGraphAddBatchMemOpNode, hipGraphBatchMemOpNodeGetParams,
/// hipGraphBatchMemOpNodeSetParams, hipGraphExecBatchMemOpNodeSetParams
/// ```
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct hipBatchMemOpNodeParams {
    pub ctx: hipCtx_t,
    pub count: ::core::ffi::c_uint,
    pub paramArray: *mut hipStreamBatchMemOpParams,
    pub flags: ::core::ffi::c_uint,
}
impl hipMemoryAdvise {
    /// Data will mostly be read and only occassionally
    /// be written to
    pub const hipMemAdviseSetReadMostly: hipMemoryAdvise = hipMemoryAdvise(1);
    /// Undo the effect of hipMemAdviseSetReadMostly
    pub const hipMemAdviseUnsetReadMostly: hipMemoryAdvise = hipMemoryAdvise(2);
    /// Set the preferred location for the data as
    /// the specified device
    pub const hipMemAdviseSetPreferredLocation: hipMemoryAdvise = hipMemoryAdvise(3);
    /// Clear the preferred location for the data
    pub const hipMemAdviseUnsetPreferredLocation: hipMemoryAdvise = hipMemoryAdvise(4);
    /// Data will be accessed by the specified device
    /// so prevent page faults as much as possible
    pub const hipMemAdviseSetAccessedBy: hipMemoryAdvise = hipMemoryAdvise(5);
    /// Let HIP to decide on the page faulting policy
    /// for the specified device
    pub const hipMemAdviseUnsetAccessedBy: hipMemoryAdvise = hipMemoryAdvise(6);
    /// The default memory model is fine-grain. That allows
    /// coherent operations between host and device, while
    /// executing kernels. The coarse-grain can be used
    /// for data that only needs to be coherent at dispatch
    /// boundaries for better performance
    pub const hipMemAdviseSetCoarseGrain: hipMemoryAdvise = hipMemoryAdvise(100);
    /// Restores cache coherency policy back to fine-grain
    pub const hipMemAdviseUnsetCoarseGrain: hipMemoryAdvise = hipMemoryAdvise(101);
}
#[repr(transparent)]
/// HIP Memory Advise values
/// @note This memory advise enumeration is used on Linux, not Windows.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipMemoryAdvise(pub ::core::ffi::c_int);
impl hipMemRangeCoherencyMode {
    /// Updates to memory with this attribute can be
    /// done coherently from all devices
    pub const hipMemRangeCoherencyModeFineGrain: hipMemRangeCoherencyMode =
        hipMemRangeCoherencyMode(0);
    /// Writes to memory with this attribute can be
    /// performed by a single device at a time
    pub const hipMemRangeCoherencyModeCoarseGrain: hipMemRangeCoherencyMode =
        hipMemRangeCoherencyMode(1);
    /// Memory region queried contains subregions with
    /// both hipMemRangeCoherencyModeFineGrain and
    /// hipMemRangeCoherencyModeCoarseGrain attributes
    pub const hipMemRangeCoherencyModeIndeterminate: hipMemRangeCoherencyMode =
        hipMemRangeCoherencyMode(2);
}
#[repr(transparent)]
/// HIP Coherency Mode
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipMemRangeCoherencyMode(pub ::core::ffi::c_int);
impl hipMemRangeAttribute {
    /// Whether the range will mostly be read and
    /// only occassionally be written to
    pub const hipMemRangeAttributeReadMostly: hipMemRangeAttribute = hipMemRangeAttribute(1);
    /// The preferred location of the range
    pub const hipMemRangeAttributePreferredLocation: hipMemRangeAttribute = hipMemRangeAttribute(2);
    /// Memory range has hipMemAdviseSetAccessedBy
    /// set for the specified device
    pub const hipMemRangeAttributeAccessedBy: hipMemRangeAttribute = hipMemRangeAttribute(3);
    /// The last location to where the range was
    /// prefetched
    pub const hipMemRangeAttributeLastPrefetchLocation: hipMemRangeAttribute =
        hipMemRangeAttribute(4);
    /// Returns coherency mode
    /// @ref hipMemRangeCoherencyMode for the range
    pub const hipMemRangeAttributeCoherencyMode: hipMemRangeAttribute = hipMemRangeAttribute(100);
}
#[repr(transparent)]
/// HIP range attributes
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipMemRangeAttribute(pub ::core::ffi::c_int);
impl hipMemPoolAttr {
    /// (value type = int)
    /// Allow @p hipMemAllocAsync to use memory asynchronously freed
    /// in another streams as long as a stream ordering dependency
    /// of the allocating stream on the free action exists.
    /// hip events and null stream interactions can create the required
    /// stream ordered dependencies. (default enabled)
    pub const hipMemPoolReuseFollowEventDependencies: hipMemPoolAttr = hipMemPoolAttr(1);
    /// (value type = int)
    /// Allow reuse of already completed frees when there is no dependency
    /// between the free and allocation. (default enabled)
    pub const hipMemPoolReuseAllowOpportunistic: hipMemPoolAttr = hipMemPoolAttr(2);
    /// (value type = int)
    /// Allow @p hipMemAllocAsync to insert new stream dependencies
    /// in order to establish the stream ordering required to reuse
    /// a piece of memory released by cuFreeAsync (default enabled).
    pub const hipMemPoolReuseAllowInternalDependencies: hipMemPoolAttr = hipMemPoolAttr(3);
    /// (value type = uint64_t)
    /// Amount of reserved memory in bytes to hold onto before trying
    /// to release memory back to the OS. When more than the release
    /// threshold bytes of memory are held by the memory pool, the
    /// allocator will try to release memory back to the OS on the
    /// next call to stream, event or context synchronize. (default 0)
    pub const hipMemPoolAttrReleaseThreshold: hipMemPoolAttr = hipMemPoolAttr(4);
    /// (value type = uint64_t)
    /// Amount of backing memory currently allocated for the mempool.
    pub const hipMemPoolAttrReservedMemCurrent: hipMemPoolAttr = hipMemPoolAttr(5);
    /// (value type = uint64_t)
    /// High watermark of backing memory allocated for the mempool since the
    /// last time it was reset. High watermark can only be reset to zero.
    pub const hipMemPoolAttrReservedMemHigh: hipMemPoolAttr = hipMemPoolAttr(6);
    /// (value type = uint64_t)
    /// Amount of memory from the pool that is currently in use by the application.
    pub const hipMemPoolAttrUsedMemCurrent: hipMemPoolAttr = hipMemPoolAttr(7);
    /// (value type = uint64_t)
    /// High watermark of the amount of memory from the pool that was in use by the application since
    /// the last time it was reset. High watermark can only be reset to zero.
    pub const hipMemPoolAttrUsedMemHigh: hipMemPoolAttr = hipMemPoolAttr(8);
}
#[repr(transparent)]
/// HIP memory pool attributes
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipMemPoolAttr(pub ::core::ffi::c_int);
impl hipMemAccessFlags {
    /// Default, make the address range not accessible
    pub const hipMemAccessFlagsProtNone: hipMemAccessFlags = hipMemAccessFlags(0);
    /// Set the address range read accessible
    pub const hipMemAccessFlagsProtRead: hipMemAccessFlags = hipMemAccessFlags(1);
    /// Set the address range read-write accessible
    pub const hipMemAccessFlagsProtReadWrite: hipMemAccessFlags = hipMemAccessFlags(3);
}
#[repr(transparent)]
/// Specifies the memory protection flags for mapping
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipMemAccessFlags(pub ::core::ffi::c_int);
/// Memory access descriptor structure is used to specify memory access
/// permissions for a virtual memory region in Virtual Memory Management API.
/// This structure changes read, and write permissions for
/// specific memory regions.
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct hipMemAccessDesc {
    /// Location on which the accessibility has to change
    pub location: hipMemLocation,
    /// Accessibility flags to set
    pub flags: hipMemAccessFlags,
}
impl hipMemAllocationType {
    pub const hipMemAllocationTypeInvalid: hipMemAllocationType = hipMemAllocationType(0);
    /// This allocation type is 'pinned', i.e. cannot migrate from its current
    /// location while the application is actively using it
    pub const hipMemAllocationTypePinned: hipMemAllocationType = hipMemAllocationType(1);
    /// This allocation type is 'pinned', i.e. cannot migrate from its current
    /// location while the application is actively using it
    pub const hipMemAllocationTypeManaged: hipMemAllocationType = hipMemAllocationType(2);
    /// This allocation type is 'pinned', i.e. cannot migrate from its current
    /// location while the application is actively using it
    pub const hipMemAllocationTypeUncached: hipMemAllocationType = hipMemAllocationType(1073741824);
    /// This allocation type is 'pinned', i.e. cannot migrate from its current
    /// location while the application is actively using it
    pub const hipMemAllocationTypeMax: hipMemAllocationType = hipMemAllocationType(2147483647);
}
#[repr(transparent)]
/// Defines the allocation types
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipMemAllocationType(pub ::core::ffi::c_int);
impl hipMemAllocationHandleType {
    /// Does not allow any export mechanism
    pub const hipMemHandleTypeNone: hipMemAllocationHandleType = hipMemAllocationHandleType(0);
    pub const hipMemHandleTypePosixFileDescriptor: hipMemAllocationHandleType =
        hipMemAllocationHandleType(1);
    /// Allows a Win32 NT handle for exporting. (HANDLE)
    pub const hipMemHandleTypeWin32: hipMemAllocationHandleType = hipMemAllocationHandleType(2);
    /// Allows a Win32 KMT handle for exporting. (D3DKMT_HANDLE)
    pub const hipMemHandleTypeWin32Kmt: hipMemAllocationHandleType = hipMemAllocationHandleType(4);
    /// Allows a fabric handle to be used for exporting.
    pub const hipMemHandleTypeFabric: hipMemAllocationHandleType = hipMemAllocationHandleType(8);
}
#[repr(transparent)]
/// Flags for specifying handle types for memory pool allocations
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipMemAllocationHandleType(pub ::core::ffi::c_int);
/// Specifies the properties of allocations made from the pool.
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct hipMemPoolProps {
    /// Allocation type. Currently must be specified as @p hipMemAllocationTypePinned
    pub allocType: hipMemAllocationType,
    /// Handle types that will be supported by allocations from the pool
    pub handleTypes: hipMemAllocationHandleType,
    /// Location where allocations should reside
    pub location: hipMemLocation,
    /// Windows-specific LPSECURITYATTRIBUTES required when @p hipMemHandleTypeWin32 is specified
    pub win32SecurityAttributes: *mut ::core::ffi::c_void,
    /// Maximum pool size. When set to 0, defaults to a system dependent value
    pub maxSize: usize,
    /// Reserved for future use, must be 0
    pub reserved: [::core::ffi::c_uchar; 56usize],
}
/// Opaque data structure for exporting a pool allocation
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct hipMemPoolPtrExportData {
    pub reserved: [::core::ffi::c_uchar; 64usize],
}
impl hipFuncAttribute {
    /// The maximum number of bytes requested for dynamically allocated shared memory
    pub const hipFuncAttributeMaxDynamicSharedMemorySize: hipFuncAttribute = hipFuncAttribute(8);
    /// Sets the percentage of total shared memory allocated as the shared memory carveout
    pub const hipFuncAttributePreferredSharedMemoryCarveout: hipFuncAttribute = hipFuncAttribute(9);
    /// The kernel must launch with a valid cluster size specified.
    pub const hipFuncAttributeClusterDimMustBeSet: hipFuncAttribute = hipFuncAttribute(10);
    /// The required cluster width in blocks
    pub const hipFuncAttributeRequiredClusterWidth: hipFuncAttribute = hipFuncAttribute(11);
    /// The required cluster height in blocks
    pub const hipFuncAttributeRequiredClusterHeight: hipFuncAttribute = hipFuncAttribute(12);
    /// The required cluster depth in blocks
    pub const hipFuncAttributeRequiredClusterDepth: hipFuncAttribute = hipFuncAttribute(13);
    /// Is the function allowed to launch with non-portable cluster size.
    pub const hipFuncAttributeNonPortableClusterSizeAllowed: hipFuncAttribute =
        hipFuncAttribute(14);
    /// The block scheduling policy of a function.
    pub const hipFuncAttributeClusterSchedulingPolicyPreference: hipFuncAttribute =
        hipFuncAttribute(15);
    pub const hipFuncAttributeMax: hipFuncAttribute = hipFuncAttribute(16);
}
#[repr(transparent)]
/// @warning On AMD devices and some Nvidia devices, these hints and controls are ignored.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipFuncAttribute(pub ::core::ffi::c_int);
impl hipFuncCache_t {
    /// no preference for shared memory or L1 (default)
    pub const hipFuncCachePreferNone: hipFuncCache_t = hipFuncCache_t(0);
    /// prefer larger shared memory and smaller L1 cache
    pub const hipFuncCachePreferShared: hipFuncCache_t = hipFuncCache_t(1);
    /// prefer larger L1 cache and smaller shared memory
    pub const hipFuncCachePreferL1: hipFuncCache_t = hipFuncCache_t(2);
    /// prefer equal size L1 cache and shared memory
    pub const hipFuncCachePreferEqual: hipFuncCache_t = hipFuncCache_t(3);
}
#[repr(transparent)]
/// @warning On AMD devices and some Nvidia devices, these hints and controls are ignored.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipFuncCache_t(pub ::core::ffi::c_int);
impl hipSharedMemConfig {
    /// The compiler selects a device-specific value for the banking.
    pub const hipSharedMemBankSizeDefault: hipSharedMemConfig = hipSharedMemConfig(0);
    /// Shared mem is banked at 4-bytes intervals and performs best
    /// when adjacent threads access data 4 bytes apart.
    pub const hipSharedMemBankSizeFourByte: hipSharedMemConfig = hipSharedMemConfig(1);
    /// Shared mem is banked at 8-byte intervals and performs best
    /// when adjacent threads access data 4 bytes apart.
    pub const hipSharedMemBankSizeEightByte: hipSharedMemConfig = hipSharedMemConfig(2);
}
#[repr(transparent)]
/// @warning On AMD devices and some Nvidia devices, these hints and controls are ignored.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipSharedMemConfig(pub ::core::ffi::c_int);
/// Struct for data in 3D
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct dim3 {
    /// x
    pub x: u32,
    /// y
    pub y: u32,
    /// z
    pub z: u32,
}
/// struct hipLaunchParams_t
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct hipLaunchParams_t {
    /// Device function symbol
    pub func: *mut ::core::ffi::c_void,
    /// Grid dimensions
    pub gridDim: dim3,
    /// Block dimensions
    pub blockDim: dim3,
    /// Arguments
    pub args: *mut *mut ::core::ffi::c_void,
    /// Shared memory
    pub sharedMem: usize,
    /// Stream identifier
    pub stream: hipStream_t,
}
/// struct hipLaunchParams_t
pub type hipLaunchParams = hipLaunchParams_t;
/// struct hipFunctionLaunchParams_t
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct hipFunctionLaunchParams_t {
    /// Kernel to launch
    pub function: hipFunction_t,
    /// Width(X) of grid in blocks
    pub gridDimX: ::core::ffi::c_uint,
    /// Height(Y) of grid in blocks
    pub gridDimY: ::core::ffi::c_uint,
    /// Depth(Z) of grid in blocks
    pub gridDimZ: ::core::ffi::c_uint,
    /// X dimension of each thread block
    pub blockDimX: ::core::ffi::c_uint,
    /// Y dimension of each thread block
    pub blockDimY: ::core::ffi::c_uint,
    /// Z dimension of each thread block
    pub blockDimZ: ::core::ffi::c_uint,
    /// Shared memory
    pub sharedMemBytes: ::core::ffi::c_uint,
    /// Stream identifier
    pub hStream: hipStream_t,
    /// Kernel parameters
    pub kernelParams: *mut *mut ::core::ffi::c_void,
}
/// struct hipFunctionLaunchParams_t
pub type hipFunctionLaunchParams = hipFunctionLaunchParams_t;
impl hipExternalMemoryHandleType_enum {
    pub const hipExternalMemoryHandleTypeOpaqueFd: hipExternalMemoryHandleType_enum =
        hipExternalMemoryHandleType_enum(1);
    pub const hipExternalMemoryHandleTypeOpaqueWin32: hipExternalMemoryHandleType_enum =
        hipExternalMemoryHandleType_enum(2);
    pub const hipExternalMemoryHandleTypeOpaqueWin32Kmt: hipExternalMemoryHandleType_enum =
        hipExternalMemoryHandleType_enum(3);
    pub const hipExternalMemoryHandleTypeD3D12Heap: hipExternalMemoryHandleType_enum =
        hipExternalMemoryHandleType_enum(4);
    pub const hipExternalMemoryHandleTypeD3D12Resource: hipExternalMemoryHandleType_enum =
        hipExternalMemoryHandleType_enum(5);
    pub const hipExternalMemoryHandleTypeD3D11Resource: hipExternalMemoryHandleType_enum =
        hipExternalMemoryHandleType_enum(6);
    pub const hipExternalMemoryHandleTypeD3D11ResourceKmt: hipExternalMemoryHandleType_enum =
        hipExternalMemoryHandleType_enum(7);
    pub const hipExternalMemoryHandleTypeNvSciBuf: hipExternalMemoryHandleType_enum =
        hipExternalMemoryHandleType_enum(8);
}
#[repr(transparent)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipExternalMemoryHandleType_enum(pub ::core::ffi::c_int);
pub use self::hipExternalMemoryHandleType_enum as hipExternalMemoryHandleType;
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Copy, Clone)]
pub struct hipExternalMemoryHandleDesc_st {
    pub type_: hipExternalMemoryHandleType,
    pub handle: hipExternalMemoryHandleDesc_st__bindgen_ty_1,
    pub size: ::core::ffi::c_ulonglong,
    pub flags: ::core::ffi::c_uint,
    pub reserved: [::core::ffi::c_uint; 16usize],
}
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Copy, Clone)]
pub union hipExternalMemoryHandleDesc_st__bindgen_ty_1 {
    pub fd: ::core::ffi::c_int,
    pub win32: hipExternalMemoryHandleDesc_st__bindgen_ty_1__bindgen_ty_1,
    pub nvSciBufObject: *const ::core::ffi::c_void,
}
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct hipExternalMemoryHandleDesc_st__bindgen_ty_1__bindgen_ty_1 {
    pub handle: *mut ::core::ffi::c_void,
    pub name: *const ::core::ffi::c_void,
}
pub type hipExternalMemoryHandleDesc = hipExternalMemoryHandleDesc_st;
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct hipExternalMemoryBufferDesc_st {
    pub offset: ::core::ffi::c_ulonglong,
    pub size: ::core::ffi::c_ulonglong,
    pub flags: ::core::ffi::c_uint,
    pub reserved: [::core::ffi::c_uint; 16usize],
}
pub type hipExternalMemoryBufferDesc = hipExternalMemoryBufferDesc_st;
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct hipExternalMemoryMipmappedArrayDesc_st {
    pub offset: ::core::ffi::c_ulonglong,
    pub formatDesc: hipChannelFormatDesc,
    pub extent: hipExtent,
    pub flags: ::core::ffi::c_uint,
    pub numLevels: ::core::ffi::c_uint,
}
pub type hipExternalMemoryMipmappedArrayDesc = hipExternalMemoryMipmappedArrayDesc_st;
pub type hipExternalMemory_t = *mut ::core::ffi::c_void;
impl hipExternalSemaphoreHandleType_enum {
    pub const hipExternalSemaphoreHandleTypeOpaqueFd: hipExternalSemaphoreHandleType_enum =
        hipExternalSemaphoreHandleType_enum(1);
    pub const hipExternalSemaphoreHandleTypeOpaqueWin32: hipExternalSemaphoreHandleType_enum =
        hipExternalSemaphoreHandleType_enum(2);
    pub const hipExternalSemaphoreHandleTypeOpaqueWin32Kmt: hipExternalSemaphoreHandleType_enum =
        hipExternalSemaphoreHandleType_enum(3);
    pub const hipExternalSemaphoreHandleTypeD3D12Fence: hipExternalSemaphoreHandleType_enum =
        hipExternalSemaphoreHandleType_enum(4);
    pub const hipExternalSemaphoreHandleTypeD3D11Fence: hipExternalSemaphoreHandleType_enum =
        hipExternalSemaphoreHandleType_enum(5);
    pub const hipExternalSemaphoreHandleTypeNvSciSync: hipExternalSemaphoreHandleType_enum =
        hipExternalSemaphoreHandleType_enum(6);
    pub const hipExternalSemaphoreHandleTypeKeyedMutex: hipExternalSemaphoreHandleType_enum =
        hipExternalSemaphoreHandleType_enum(7);
    pub const hipExternalSemaphoreHandleTypeKeyedMutexKmt: hipExternalSemaphoreHandleType_enum =
        hipExternalSemaphoreHandleType_enum(8);
    pub const hipExternalSemaphoreHandleTypeTimelineSemaphoreFd:
        hipExternalSemaphoreHandleType_enum = hipExternalSemaphoreHandleType_enum(9);
    pub const hipExternalSemaphoreHandleTypeTimelineSemaphoreWin32:
        hipExternalSemaphoreHandleType_enum = hipExternalSemaphoreHandleType_enum(10);
}
#[repr(transparent)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipExternalSemaphoreHandleType_enum(pub ::core::ffi::c_int);
pub use self::hipExternalSemaphoreHandleType_enum as hipExternalSemaphoreHandleType;
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Copy, Clone)]
pub struct hipExternalSemaphoreHandleDesc_st {
    pub type_: hipExternalSemaphoreHandleType,
    pub handle: hipExternalSemaphoreHandleDesc_st__bindgen_ty_1,
    pub flags: ::core::ffi::c_uint,
    pub reserved: [::core::ffi::c_uint; 16usize],
}
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Copy, Clone)]
pub union hipExternalSemaphoreHandleDesc_st__bindgen_ty_1 {
    pub fd: ::core::ffi::c_int,
    pub win32: hipExternalSemaphoreHandleDesc_st__bindgen_ty_1__bindgen_ty_1,
    pub NvSciSyncObj: *const ::core::ffi::c_void,
}
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct hipExternalSemaphoreHandleDesc_st__bindgen_ty_1__bindgen_ty_1 {
    pub handle: *mut ::core::ffi::c_void,
    pub name: *const ::core::ffi::c_void,
}
pub type hipExternalSemaphoreHandleDesc = hipExternalSemaphoreHandleDesc_st;
pub type hipExternalSemaphore_t = *mut ::core::ffi::c_void;
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Copy, Clone)]
pub struct hipExternalSemaphoreSignalParams_st {
    pub params: hipExternalSemaphoreSignalParams_st__bindgen_ty_1,
    pub flags: ::core::ffi::c_uint,
    pub reserved: [::core::ffi::c_uint; 16usize],
}
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Copy, Clone)]
pub struct hipExternalSemaphoreSignalParams_st__bindgen_ty_1 {
    pub fence: hipExternalSemaphoreSignalParams_st__bindgen_ty_1__bindgen_ty_1,
    pub nvSciSync: hipExternalSemaphoreSignalParams_st__bindgen_ty_1__bindgen_ty_2,
    pub keyedMutex: hipExternalSemaphoreSignalParams_st__bindgen_ty_1__bindgen_ty_3,
    pub reserved: [::core::ffi::c_uint; 12usize],
}
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct hipExternalSemaphoreSignalParams_st__bindgen_ty_1__bindgen_ty_1 {
    pub value: ::core::ffi::c_ulonglong,
}
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Copy, Clone)]
pub union hipExternalSemaphoreSignalParams_st__bindgen_ty_1__bindgen_ty_2 {
    pub fence: *mut ::core::ffi::c_void,
    pub reserved: ::core::ffi::c_ulonglong,
}
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct hipExternalSemaphoreSignalParams_st__bindgen_ty_1__bindgen_ty_3 {
    pub key: ::core::ffi::c_ulonglong,
}
pub type hipExternalSemaphoreSignalParams = hipExternalSemaphoreSignalParams_st;
/// External semaphore wait parameters, compatible with driver type
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Copy, Clone)]
pub struct hipExternalSemaphoreWaitParams_st {
    pub params: hipExternalSemaphoreWaitParams_st__bindgen_ty_1,
    pub flags: ::core::ffi::c_uint,
    pub reserved: [::core::ffi::c_uint; 16usize],
}
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Copy, Clone)]
pub struct hipExternalSemaphoreWaitParams_st__bindgen_ty_1 {
    pub fence: hipExternalSemaphoreWaitParams_st__bindgen_ty_1__bindgen_ty_1,
    pub nvSciSync: hipExternalSemaphoreWaitParams_st__bindgen_ty_1__bindgen_ty_2,
    pub keyedMutex: hipExternalSemaphoreWaitParams_st__bindgen_ty_1__bindgen_ty_3,
    pub reserved: [::core::ffi::c_uint; 10usize],
}
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct hipExternalSemaphoreWaitParams_st__bindgen_ty_1__bindgen_ty_1 {
    pub value: ::core::ffi::c_ulonglong,
}
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Copy, Clone)]
pub union hipExternalSemaphoreWaitParams_st__bindgen_ty_1__bindgen_ty_2 {
    pub fence: *mut ::core::ffi::c_void,
    pub reserved: ::core::ffi::c_ulonglong,
}
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct hipExternalSemaphoreWaitParams_st__bindgen_ty_1__bindgen_ty_3 {
    pub key: ::core::ffi::c_ulonglong,
    pub timeoutMs: ::core::ffi::c_uint,
}
/// External semaphore wait parameters, compatible with driver type
pub type hipExternalSemaphoreWaitParams = hipExternalSemaphoreWaitParams_st;
impl hipGraphicsRegisterFlags {
    pub const hipGraphicsRegisterFlagsNone: hipGraphicsRegisterFlags = hipGraphicsRegisterFlags(0);
    /// HIP will not write to this registered resource, read only
    pub const hipGraphicsRegisterFlagsReadOnly: hipGraphicsRegisterFlags =
        hipGraphicsRegisterFlags(1);
    pub const hipGraphicsRegisterFlagsWriteDiscard: hipGraphicsRegisterFlags =
        hipGraphicsRegisterFlags(2);
    /// HIP will bind this resource to a surface, read and write
    pub const hipGraphicsRegisterFlagsSurfaceLoadStore: hipGraphicsRegisterFlags =
        hipGraphicsRegisterFlags(4);
    pub const hipGraphicsRegisterFlagsTextureGather: hipGraphicsRegisterFlags =
        hipGraphicsRegisterFlags(8);
}
#[repr(transparent)]
/// HIP Access falgs for Interop resources.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipGraphicsRegisterFlags(pub ::core::ffi::c_int);
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug)]
pub struct _hipGraphicsResource {
    _unused: [u8; 0],
}
pub type hipGraphicsResource = _hipGraphicsResource;
pub type hipGraphicsResource_t = *mut hipGraphicsResource;
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug)]
pub struct ihipGraph {
    _unused: [u8; 0],
}
/// An opaque value that represents a hip graph
pub type hipGraph_t = *mut ihipGraph;
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug)]
pub struct hipGraphNode {
    _unused: [u8; 0],
}
/// An opaque value that represents a hip graph node
pub type hipGraphNode_t = *mut hipGraphNode;
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug)]
pub struct hipGraphExec {
    _unused: [u8; 0],
}
/// An opaque value that represents a hip graph Exec
pub type hipGraphExec_t = *mut hipGraphExec;
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug)]
pub struct hipUserObject {
    _unused: [u8; 0],
}
/// An opaque value that represents a user obj
pub type hipUserObject_t = *mut hipUserObject;
impl hipGraphNodeType {
    /// GPU kernel node
    pub const hipGraphNodeTypeKernel: hipGraphNodeType = hipGraphNodeType(0);
    /// Memcpy node
    pub const hipGraphNodeTypeMemcpy: hipGraphNodeType = hipGraphNodeType(1);
    /// Memset node
    pub const hipGraphNodeTypeMemset: hipGraphNodeType = hipGraphNodeType(2);
    /// Host (executable) node
    pub const hipGraphNodeTypeHost: hipGraphNodeType = hipGraphNodeType(3);
    /// Node which executes an embedded graph
    pub const hipGraphNodeTypeGraph: hipGraphNodeType = hipGraphNodeType(4);
    /// Empty (no-op) node
    pub const hipGraphNodeTypeEmpty: hipGraphNodeType = hipGraphNodeType(5);
    /// External event wait node
    pub const hipGraphNodeTypeWaitEvent: hipGraphNodeType = hipGraphNodeType(6);
    /// External event record node
    pub const hipGraphNodeTypeEventRecord: hipGraphNodeType = hipGraphNodeType(7);
    /// External Semaphore signal node
    pub const hipGraphNodeTypeExtSemaphoreSignal: hipGraphNodeType = hipGraphNodeType(8);
    /// External Semaphore wait node
    pub const hipGraphNodeTypeExtSemaphoreWait: hipGraphNodeType = hipGraphNodeType(9);
    /// Memory alloc node
    pub const hipGraphNodeTypeMemAlloc: hipGraphNodeType = hipGraphNodeType(10);
    /// Memory free node
    pub const hipGraphNodeTypeMemFree: hipGraphNodeType = hipGraphNodeType(11);
    /// MemcpyFromSymbol node
    pub const hipGraphNodeTypeMemcpyFromSymbol: hipGraphNodeType = hipGraphNodeType(12);
    /// MemcpyToSymbol node
    pub const hipGraphNodeTypeMemcpyToSymbol: hipGraphNodeType = hipGraphNodeType(13);
    /// BatchMemOp node
    pub const hipGraphNodeTypeBatchMemOp: hipGraphNodeType = hipGraphNodeType(14);
    pub const hipGraphNodeTypeCount: hipGraphNodeType = hipGraphNodeType(15);
}
#[repr(transparent)]
/// hipGraphNodeType
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipGraphNodeType(pub ::core::ffi::c_int);
pub type hipHostFn_t =
    ::std::option::Option<unsafe extern "C" fn(userData: *mut ::core::ffi::c_void)>;
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct hipHostNodeParams {
    pub fn_: hipHostFn_t,
    pub userData: *mut ::core::ffi::c_void,
}
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct hipKernelNodeParams {
    pub blockDim: dim3,
    pub extra: *mut *mut ::core::ffi::c_void,
    pub func: *mut ::core::ffi::c_void,
    pub gridDim: dim3,
    pub kernelParams: *mut *mut ::core::ffi::c_void,
    pub sharedMemBytes: ::core::ffi::c_uint,
}
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct hipMemsetParams {
    pub dst: *mut ::core::ffi::c_void,
    pub elementSize: ::core::ffi::c_uint,
    pub height: usize,
    pub pitch: usize,
    pub value: ::core::ffi::c_uint,
    pub width: usize,
}
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct hipMemAllocNodeParams {
    /// Pool properties, which contain where
    /// the location should reside
    pub poolProps: hipMemPoolProps,
    /// The number of memory access descriptors.
    pub accessDescs: *const hipMemAccessDesc,
    /// The number of access descriptors.
    /// Must not be bigger than the number of GPUs
    pub accessDescCount: usize,
    /// The size of the requested allocation in bytes
    pub bytesize: usize,
    /// Returned device address of the allocation
    pub dptr: *mut ::core::ffi::c_void,
}
impl hipAccessProperty {
    /// Normal cache persistence.
    pub const hipAccessPropertyNormal: hipAccessProperty = hipAccessProperty(0);
    /// Streaming access is less likely to persist from cache
    pub const hipAccessPropertyStreaming: hipAccessProperty = hipAccessProperty(1);
    /// Persisting access is more likely to persist in cache
    pub const hipAccessPropertyPersisting: hipAccessProperty = hipAccessProperty(2);
}
#[repr(transparent)]
/// Specifies performance hint with hipAccessPolicyWindow
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipAccessProperty(pub ::core::ffi::c_int);
/// Specifies access policy for a window, a contiguous extent of memory
/// beginning at base_ptr and ending at base_ptr + num_bytes.
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct hipAccessPolicyWindow {
    /// Starting address of the access policy window
    pub base_ptr: *mut ::core::ffi::c_void,
    /// hipAccessProperty set for hit
    pub hitProp: hipAccessProperty,
    /// hitRatio specifies percentage of lines assigned hitProp
    pub hitRatio: f32,
    /// hipAccessProperty set for miss
    pub missProp: hipAccessProperty,
    /// Size in bytes of the window policy.
    pub num_bytes: usize,
}
/// Memory Synchronization Domain map
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct hipLaunchMemSyncDomainMap {
    /// The default domain ID to use for designated kernels
    pub default_: ::core::ffi::c_uchar,
    /// The remote domain ID to use for designated kernels
    pub remote: ::core::ffi::c_uchar,
}
impl hipLaunchMemSyncDomain {
    /// Launch kernels in the default domain
    pub const hipLaunchMemSyncDomainDefault: hipLaunchMemSyncDomain = hipLaunchMemSyncDomain(0);
    /// Launch kernels in the remote domain
    pub const hipLaunchMemSyncDomainRemote: hipLaunchMemSyncDomain = hipLaunchMemSyncDomain(1);
}
#[repr(transparent)]
/// Memory Synchronization Domain
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipLaunchMemSyncDomain(pub ::core::ffi::c_int);
impl hipSynchronizationPolicy {
    /// Default Synchronization Policy. Host thread waits actively
    pub const hipSyncPolicyAuto: hipSynchronizationPolicy = hipSynchronizationPolicy(1);
    /// Host thread spins in tight loop waiting for completition
    pub const hipSyncPolicySpin: hipSynchronizationPolicy = hipSynchronizationPolicy(2);
    /// Host spins but yields to other threads, reducing CPU usage
    pub const hipSyncPolicyYield: hipSynchronizationPolicy = hipSynchronizationPolicy(3);
    /// Host thread blocks (sleeps) until the stream completes
    pub const hipSyncPolicyBlockingSync: hipSynchronizationPolicy = hipSynchronizationPolicy(4);
}
#[repr(transparent)]
/// Stream Synchronization Policy.
/// Can be set with hipStreamSetAttribute
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipSynchronizationPolicy(pub ::core::ffi::c_int);
impl hipClusterSchedulingPolicy {
    /// the default scheduling policy
    pub const hipClusterSchedulingPolicyDefault: hipClusterSchedulingPolicy =
        hipClusterSchedulingPolicy(0);
    /// distribute blocks evenly across cluster's CUs
    pub const hipClusterSchedulingPolicySpread: hipClusterSchedulingPolicy =
        hipClusterSchedulingPolicy(1);
    pub const hipClusterSchedulingPolicyLoadBalancing: hipClusterSchedulingPolicy =
        hipClusterSchedulingPolicy(2);
}
#[repr(transparent)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipClusterSchedulingPolicy(pub ::core::ffi::c_int);
impl hipExtDynDataPrefetchTemporal {
    /// Regular temporal locality
    pub const hipExtDynDataPrefetchTemporalRegular: hipExtDynDataPrefetchTemporal =
        hipExtDynDataPrefetchTemporal(0);
    /// High temporal locality (prefer caching)
    pub const hipExtDynDataPrefetchTemporalHigh: hipExtDynDataPrefetchTemporal =
        hipExtDynDataPrefetchTemporal(1);
}
#[repr(transparent)]
/// Temporal locality hint for dynamic data prefetch.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipExtDynDataPrefetchTemporal(pub ::core::ffi::c_int);
/// Describes one 2D memory region to prefetch into L2 cache.
/// @p address must be aligned to the device's L2 cache line size.
/// @p width is measured in bytes and must be a multiple of the cache line size.
/// @p height is the number of rows to prefetch.
/// @p stride is the byte stride between the start of consecutive rows.
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct hipExtDynDataPrefetchRegion {
    /// Base address (must be cache-line aligned)
    pub address: *mut ::core::ffi::c_void,
    /// Stride between row starts in bytes
    pub stride: usize,
    /// Width of each row in bytes (must be a multiple of cache line size)
    pub width: usize,
    /// Number of rows to prefetch
    pub height: usize,
}
/// Configuration for dynamic data prefetch.
/// Pointed to by a launch attribute via @ref hipLaunchAttributeExtDynDataPrefetch.
/// @p numRegions must not exceed the device limit queried via
/// @ref hipDeviceAttributeMaxDynDataPrefetchRegions (use @ref hipDeviceGetAttribute).
/// Cooperative prefetch is always enabled internally; the user only controls
/// the temporal policy.
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct hipExtDynDataPrefetchConfig {
    /// Number of valid regions (1-max)
    pub numRegions: ::core::ffi::c_uint,
    /// Cache retention policy for prefetched data
    pub temporal: hipExtDynDataPrefetchTemporal,
    /// Prefetch regions
    pub regions: [hipExtDynDataPrefetchRegion; 2usize],
}
impl hipLaunchAttributeID {
    /// Ignored entry
    pub const hipLaunchAttributeIgnore: hipLaunchAttributeID = hipLaunchAttributeID(0);
    /// Valid for Streams, graph nodes, launches
    pub const hipLaunchAttributeAccessPolicyWindow: hipLaunchAttributeID = hipLaunchAttributeID(1);
    /// Valid for graph nodes, launches
    pub const hipLaunchAttributeCooperative: hipLaunchAttributeID = hipLaunchAttributeID(2);
    /// Valid for streams
    pub const hipLaunchAttributeSynchronizationPolicy: hipLaunchAttributeID =
        hipLaunchAttributeID(3);
    /// Valid for graph nodes, launches
    pub const hipLaunchAttributeClusterDimension: hipLaunchAttributeID = hipLaunchAttributeID(4);
    /// Valid for graph nodes, launches
    pub const hipLaunchAttributeClusterSchedulingPolicyPreference: hipLaunchAttributeID =
        hipLaunchAttributeID(5);
    /// Valid for graph node, streams, launches
    pub const hipLaunchAttributePriority: hipLaunchAttributeID = hipLaunchAttributeID(8);
    /// Valid for streams, graph nodes, launches
    pub const hipLaunchAttributeMemSyncDomainMap: hipLaunchAttributeID = hipLaunchAttributeID(9);
    /// Valid for streams, graph nodes, launches
    pub const hipLaunchAttributeMemSyncDomain: hipLaunchAttributeID = hipLaunchAttributeID(10);
    /// Valid for launches. Prefetch data into L2 before kernel execution.
    pub const hipLaunchAttributeExtDynDataPrefetch: hipLaunchAttributeID =
        hipLaunchAttributeID(1024);
    pub const hipLaunchAttributeMax: hipLaunchAttributeID = hipLaunchAttributeID(1025);
}
#[repr(transparent)]
/// Launch Attribute ID
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipLaunchAttributeID(pub ::core::ffi::c_int);
pub type hipStreamAttrID = hipLaunchAttributeID;
/// Launch Attribute Value
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Copy, Clone)]
pub union hipLaunchAttributeValue {
    /// 64 byte padding
    pub pad: [::core::ffi::c_char; 64usize],
    /// Value of launch attribute ::hipLaunchAttributeAccessPolicyWindow.
    pub accessPolicyWindow: hipAccessPolicyWindow,
    /// Value of launch attribute ::hipLaunchAttributeCooperative. Indicates
    /// whether the kernel is cooperative.
    pub cooperative: ::core::ffi::c_int,
    /// Value of launch attribute :: hipLaunchAttributePriority. Execution priority of
    /// kernel
    pub priority: ::core::ffi::c_int,
    /// Value of launch attribute :: hipLaunchAttributeSynchronizationPolicy. Used
    /// to work queued up in stream
    pub syncPolicy: hipSynchronizationPolicy,
    /// Value of launch attribute hipLaunchAttributeMemSyncDomainMap
    pub memSyncDomainMap: hipLaunchMemSyncDomainMap,
    /// Value of launch attribute hipLaunchAttributeMemSyncDomain
    pub memSyncDomain: hipLaunchMemSyncDomain,
    pub clusterDim: hipLaunchAttributeValue__bindgen_ty_1,
    /// Value of launch attribute :: hipLaunchAttributeClusterSchedulingPolicyPreference
    /// determines the preferred strategy for distributing blocks within a compute cluster
    pub clusterSchedulingPolicyPreference: hipClusterSchedulingPolicy,
    /// Value of launch attribute ::hipLaunchAttributeExtDynDataPrefetch
    pub dynDataPrefetch: *const hipExtDynDataPrefetchConfig,
}
/// Specifies the desired cluster dimensions for a kernel launch.
/// This opaque type is used as the value for the launch attribute
/// ::hipLaunchAttributeClusterDimension. It defines the dimensions of the
/// compute cluster in terms of blocks, where each field must evenly divide
/// the corresponding grid dimension:
///  - \\p x: Number of blocks along the X-axis.
///  - \\p y: Number of blocks along the Y-axis.
///  - \\p z: Number of blocks along the Z-axis.
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct hipLaunchAttributeValue__bindgen_ty_1 {
    pub x: ::core::ffi::c_uint,
    pub y: ::core::ffi::c_uint,
    pub z: ::core::ffi::c_uint,
}
impl hipGraphExecUpdateResult {
    /// The update succeeded
    pub const hipGraphExecUpdateSuccess: hipGraphExecUpdateResult = hipGraphExecUpdateResult(0);
    /// The update failed for an unexpected reason which is described
    /// in the return value of the function
    pub const hipGraphExecUpdateError: hipGraphExecUpdateResult = hipGraphExecUpdateResult(1);
    /// The update failed because the topology changed
    pub const hipGraphExecUpdateErrorTopologyChanged: hipGraphExecUpdateResult =
        hipGraphExecUpdateResult(2);
    /// The update failed because a node type changed
    pub const hipGraphExecUpdateErrorNodeTypeChanged: hipGraphExecUpdateResult =
        hipGraphExecUpdateResult(3);
    pub const hipGraphExecUpdateErrorFunctionChanged: hipGraphExecUpdateResult =
        hipGraphExecUpdateResult(4);
    pub const hipGraphExecUpdateErrorParametersChanged: hipGraphExecUpdateResult =
        hipGraphExecUpdateResult(5);
    pub const hipGraphExecUpdateErrorNotSupported: hipGraphExecUpdateResult =
        hipGraphExecUpdateResult(6);
    pub const hipGraphExecUpdateErrorUnsupportedFunctionChange: hipGraphExecUpdateResult =
        hipGraphExecUpdateResult(7);
}
#[repr(transparent)]
/// Graph execution update result
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipGraphExecUpdateResult(pub ::core::ffi::c_int);
impl hipStreamCaptureMode {
    pub const hipStreamCaptureModeGlobal: hipStreamCaptureMode = hipStreamCaptureMode(0);
    pub const hipStreamCaptureModeThreadLocal: hipStreamCaptureMode = hipStreamCaptureMode(1);
    pub const hipStreamCaptureModeRelaxed: hipStreamCaptureMode = hipStreamCaptureMode(2);
}
#[repr(transparent)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipStreamCaptureMode(pub ::core::ffi::c_int);
impl hipStreamCaptureStatus {
    /// Stream is not capturing
    pub const hipStreamCaptureStatusNone: hipStreamCaptureStatus = hipStreamCaptureStatus(0);
    /// Stream is actively capturing
    pub const hipStreamCaptureStatusActive: hipStreamCaptureStatus = hipStreamCaptureStatus(1);
    /// Stream is part of a capture sequence that has been
    /// invalidated, but not terminated
    pub const hipStreamCaptureStatusInvalidated: hipStreamCaptureStatus = hipStreamCaptureStatus(2);
}
#[repr(transparent)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipStreamCaptureStatus(pub ::core::ffi::c_int);
impl hipStreamUpdateCaptureDependenciesFlags {
    /// Add new nodes to the dependency set
    pub const hipStreamAddCaptureDependencies: hipStreamUpdateCaptureDependenciesFlags =
        hipStreamUpdateCaptureDependenciesFlags(0);
    /// Replace the dependency set with the new nodes
    pub const hipStreamSetCaptureDependencies: hipStreamUpdateCaptureDependenciesFlags =
        hipStreamUpdateCaptureDependenciesFlags(1);
}
#[repr(transparent)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipStreamUpdateCaptureDependenciesFlags(pub ::core::ffi::c_int);
impl hipGraphMemAttributeType {
    pub const hipGraphMemAttrUsedMemCurrent: hipGraphMemAttributeType = hipGraphMemAttributeType(0);
    /// High watermark of memory, in bytes, associated with graphs since
    /// the last time.
    pub const hipGraphMemAttrUsedMemHigh: hipGraphMemAttributeType = hipGraphMemAttributeType(1);
    /// Amount of memory, in bytes, currently allocated for
    /// graphs.
    pub const hipGraphMemAttrReservedMemCurrent: hipGraphMemAttributeType =
        hipGraphMemAttributeType(2);
    /// High watermark of memory, in bytes, currently allocated for
    /// graphs
    pub const hipGraphMemAttrReservedMemHigh: hipGraphMemAttributeType =
        hipGraphMemAttributeType(3);
}
#[repr(transparent)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipGraphMemAttributeType(pub ::core::ffi::c_int);
impl hipUserObjectFlags {
    /// Destructor execution is not synchronized.
    pub const hipUserObjectNoDestructorSync: hipUserObjectFlags = hipUserObjectFlags(1);
}
#[repr(transparent)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipUserObjectFlags(pub ::core::ffi::c_int);
impl hipUserObjectRetainFlags {
    /// Add new reference or retain.
    pub const hipGraphUserObjectMove: hipUserObjectRetainFlags = hipUserObjectRetainFlags(1);
}
#[repr(transparent)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipUserObjectRetainFlags(pub ::core::ffi::c_int);
impl hipGraphInstantiateFlags {
    pub const hipGraphInstantiateFlagAutoFreeOnLaunch: hipGraphInstantiateFlags =
        hipGraphInstantiateFlags(1);
    /// Automatically upload the graph after instantiation.
    pub const hipGraphInstantiateFlagUpload: hipGraphInstantiateFlags = hipGraphInstantiateFlags(2);
    pub const hipGraphInstantiateFlagDeviceLaunch: hipGraphInstantiateFlags =
        hipGraphInstantiateFlags(4);
    pub const hipGraphInstantiateFlagUseNodePriority: hipGraphInstantiateFlags =
        hipGraphInstantiateFlags(8);
}
#[repr(transparent)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipGraphInstantiateFlags(pub ::core::ffi::c_int);
impl hipGraphDebugDotFlags {
    pub const hipGraphDebugDotFlagsVerbose: hipGraphDebugDotFlags = hipGraphDebugDotFlags(1);
    /// Adds hipKernelNodeParams to output
    pub const hipGraphDebugDotFlagsKernelNodeParams: hipGraphDebugDotFlags =
        hipGraphDebugDotFlags(4);
    /// Adds hipMemcpy3DParms to output
    pub const hipGraphDebugDotFlagsMemcpyNodeParams: hipGraphDebugDotFlags =
        hipGraphDebugDotFlags(8);
    /// Adds hipMemsetParams to output
    pub const hipGraphDebugDotFlagsMemsetNodeParams: hipGraphDebugDotFlags =
        hipGraphDebugDotFlags(16);
    /// Adds hipHostNodeParams to output
    pub const hipGraphDebugDotFlagsHostNodeParams: hipGraphDebugDotFlags =
        hipGraphDebugDotFlags(32);
    pub const hipGraphDebugDotFlagsEventNodeParams: hipGraphDebugDotFlags =
        hipGraphDebugDotFlags(64);
    pub const hipGraphDebugDotFlagsExtSemasSignalNodeParams: hipGraphDebugDotFlags =
        hipGraphDebugDotFlags(128);
    pub const hipGraphDebugDotFlagsExtSemasWaitNodeParams: hipGraphDebugDotFlags =
        hipGraphDebugDotFlags(256);
    pub const hipGraphDebugDotFlagsKernelNodeAttributes: hipGraphDebugDotFlags =
        hipGraphDebugDotFlags(512);
    pub const hipGraphDebugDotFlagsHandles: hipGraphDebugDotFlags = hipGraphDebugDotFlags(1024);
}
#[repr(transparent)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipGraphDebugDotFlags(pub ::core::ffi::c_int);
impl hipGraphInstantiateResult {
    /// Instantiation Success
    pub const hipGraphInstantiateSuccess: hipGraphInstantiateResult = hipGraphInstantiateResult(0);
    /// Instantiation failed for an
    /// unexpected reason which is described in the return value of the function
    pub const hipGraphInstantiateError: hipGraphInstantiateResult = hipGraphInstantiateResult(1);
    /// Instantiation failed due
    /// to invalid structure, such as cycles
    pub const hipGraphInstantiateInvalidStructure: hipGraphInstantiateResult =
        hipGraphInstantiateResult(2);
    /// Instantiation for device launch failed
    /// because the graph contained an unsupported operation
    pub const hipGraphInstantiateNodeOperationNotSupported: hipGraphInstantiateResult =
        hipGraphInstantiateResult(3);
    /// Instantiation for device launch failed
    /// due to the nodes belonging to different contexts
    pub const hipGraphInstantiateMultipleDevicesNotSupported: hipGraphInstantiateResult =
        hipGraphInstantiateResult(4);
}
#[repr(transparent)]
/// hipGraphInstantiateWithParams results
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipGraphInstantiateResult(pub ::core::ffi::c_int);
/// Graph Instantiation parameters
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct hipGraphInstantiateParams {
    /// The node which caused instantiation to fail, if any
    pub errNode_out: hipGraphNode_t,
    /// Instantiation flags
    pub flags: ::core::ffi::c_ulonglong,
    /// Whether instantiation was successful.
    /// If it failed, the reason why
    pub result_out: hipGraphInstantiateResult,
    /// Upload stream
    pub uploadStream: hipStream_t,
}
/// Memory allocation properties
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Copy, Clone)]
pub struct hipMemAllocationProp {
    /// Memory allocation type
    pub type_: hipMemAllocationType,
    pub __bindgen_anon_1: hipMemAllocationProp__bindgen_ty_1,
    /// Memory location
    pub location: hipMemLocation,
    /// Metadata for Win32 handles
    pub win32HandleMetaData: *mut ::core::ffi::c_void,
    pub allocFlags: hipMemAllocationProp__bindgen_ty_2,
}
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Copy, Clone)]
pub union hipMemAllocationProp__bindgen_ty_1 {
    /// Requested handle type
    pub requestedHandleType: hipMemAllocationHandleType,
    /// Requested handle types
    pub requestedHandleTypes: hipMemAllocationHandleType,
}
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct hipMemAllocationProp__bindgen_ty_2 {
    /// Compression type
    pub compressionType: ::core::ffi::c_uchar,
    /// RDMA capable
    pub gpuDirectRDMACapable: ::core::ffi::c_uchar,
    /// Usage
    pub usage: ::core::ffi::c_ushort,
}
/// External semaphore signal node parameters
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct hipExternalSemaphoreSignalNodeParams {
    pub extSemArray: *mut hipExternalSemaphore_t,
    pub paramsArray: *const hipExternalSemaphoreSignalParams,
    pub numExtSems: ::core::ffi::c_uint,
}
/// External semaphore wait node parameters
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct hipExternalSemaphoreWaitNodeParams {
    pub extSemArray: *mut hipExternalSemaphore_t,
    pub paramsArray: *const hipExternalSemaphoreWaitParams,
    pub numExtSems: ::core::ffi::c_uint,
}
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug)]
pub struct ihipMemGenericAllocationHandle {
    _unused: [u8; 0],
}
/// Generic handle for memory allocation
pub type hipMemGenericAllocationHandle_t = *mut ihipMemGenericAllocationHandle;
impl hipMemAllocationGranularity_flags {
    /// Minimum granularity
    pub const hipMemAllocationGranularityMinimum: hipMemAllocationGranularity_flags =
        hipMemAllocationGranularity_flags(0);
    /// Recommended granularity for performance
    pub const hipMemAllocationGranularityRecommended: hipMemAllocationGranularity_flags =
        hipMemAllocationGranularity_flags(1);
}
#[repr(transparent)]
/// Flags for granularity
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipMemAllocationGranularity_flags(pub ::core::ffi::c_int);
impl hipMemHandleType {
    /// Generic handle type
    pub const hipMemHandleTypeGeneric: hipMemHandleType = hipMemHandleType(0);
}
#[repr(transparent)]
/// Memory handle type
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipMemHandleType(pub ::core::ffi::c_int);
impl hipMemOperationType {
    /// Map operation
    pub const hipMemOperationTypeMap: hipMemOperationType = hipMemOperationType(1);
    /// Unmap operation
    pub const hipMemOperationTypeUnmap: hipMemOperationType = hipMemOperationType(2);
}
#[repr(transparent)]
/// Memory operation types
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipMemOperationType(pub ::core::ffi::c_int);
impl hipArraySparseSubresourceType {
    /// Sparse level
    pub const hipArraySparseSubresourceTypeSparseLevel: hipArraySparseSubresourceType =
        hipArraySparseSubresourceType(0);
    /// Miptail
    pub const hipArraySparseSubresourceTypeMiptail: hipArraySparseSubresourceType =
        hipArraySparseSubresourceType(1);
}
#[repr(transparent)]
/// Subresource types for sparse arrays
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipArraySparseSubresourceType(pub ::core::ffi::c_int);
/// Map info for arrays
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Copy, Clone)]
pub struct hipArrayMapInfo {
    /// Resource type
    pub resourceType: hipResourceType,
    pub resource: hipArrayMapInfo__bindgen_ty_1,
    /// Sparse subresource type
    pub subresourceType: hipArraySparseSubresourceType,
    pub subresource: hipArrayMapInfo__bindgen_ty_2,
    /// Memory operation type
    pub memOperationType: hipMemOperationType,
    /// Memory handle type
    pub memHandleType: hipMemHandleType,
    pub memHandle: hipArrayMapInfo__bindgen_ty_3,
    /// Offset within the memory
    pub offset: ::core::ffi::c_ulonglong,
    /// Device ordinal bit mask
    pub deviceBitMask: ::core::ffi::c_uint,
    /// flags for future use, must be zero now.
    pub flags: ::core::ffi::c_uint,
    /// Reserved for future use, must be zero now.
    pub reserved: [::core::ffi::c_uint; 2usize],
}
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Copy, Clone)]
pub union hipArrayMapInfo__bindgen_ty_1 {
    pub mipmap: hipMipmappedArray,
    pub array: hipArray_t,
}
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Copy, Clone)]
pub union hipArrayMapInfo__bindgen_ty_2 {
    pub sparseLevel: hipArrayMapInfo__bindgen_ty_2__bindgen_ty_1,
    pub miptail: hipArrayMapInfo__bindgen_ty_2__bindgen_ty_2,
}
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct hipArrayMapInfo__bindgen_ty_2__bindgen_ty_1 {
    /// For mipmapped arrays must be a valid mipmap level. For arrays must be zero
    pub level: ::core::ffi::c_uint,
    /// For layered arrays must be a valid layer index. Otherwise, must be zero
    pub layer: ::core::ffi::c_uint,
    /// X offset in elements
    pub offsetX: ::core::ffi::c_uint,
    /// Y offset in elements
    pub offsetY: ::core::ffi::c_uint,
    /// Z offset in elements
    pub offsetZ: ::core::ffi::c_uint,
    /// Width in elements
    pub extentWidth: ::core::ffi::c_uint,
    /// Height in elements
    pub extentHeight: ::core::ffi::c_uint,
    /// Depth in elements
    pub extentDepth: ::core::ffi::c_uint,
}
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct hipArrayMapInfo__bindgen_ty_2__bindgen_ty_2 {
    /// For layered arrays must be a valid layer index. Otherwise, must be zero
    pub layer: ::core::ffi::c_uint,
    /// Offset within mip tail
    pub offset: ::core::ffi::c_ulonglong,
    /// Extent in bytes
    pub size: ::core::ffi::c_ulonglong,
}
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Copy, Clone)]
pub union hipArrayMapInfo__bindgen_ty_3 {
    pub memHandle: hipMemGenericAllocationHandle_t,
}
/// Memcpy node params
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct hipMemcpyNodeParams {
    /// Must be zero.
    pub flags: ::core::ffi::c_int,
    /// Must be zero.
    pub reserved: [::core::ffi::c_int; 3usize],
    /// Params set for the memory copy.
    pub copyParams: hipMemcpy3DParms,
}
/// Child graph node params
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct hipChildGraphNodeParams {
    /// Either the child graph to clone into the node, or
    /// a handle to the graph possesed by the node used during query
    pub graph: hipGraph_t,
}
/// Event record node params
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct hipEventWaitNodeParams {
    /// Event to wait on
    pub event: hipEvent_t,
}
/// Event record node params
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct hipEventRecordNodeParams {
    /// The event to be recorded when node executes
    pub event: hipEvent_t,
}
/// Memory free node params
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct hipMemFreeNodeParams {
    /// the pointer to be freed
    pub dptr: *mut ::core::ffi::c_void,
}
/// Params for different graph nodes
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Copy, Clone)]
pub struct hipGraphNodeParams {
    pub type_: hipGraphNodeType,
    pub reserved0: [::core::ffi::c_int; 3usize],
    pub __bindgen_anon_1: hipGraphNodeParams__bindgen_ty_1,
    pub reserved2: ::core::ffi::c_longlong,
}
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Copy, Clone)]
pub union hipGraphNodeParams__bindgen_ty_1 {
    pub reserved1: [::core::ffi::c_longlong; 29usize],
    pub kernel: hipKernelNodeParams,
    pub memcpy: hipMemcpyNodeParams,
    pub memset: hipMemsetParams,
    pub host: hipHostNodeParams,
    pub graph: hipChildGraphNodeParams,
    pub eventWait: hipEventWaitNodeParams,
    pub eventRecord: hipEventRecordNodeParams,
    pub extSemSignal: hipExternalSemaphoreSignalNodeParams,
    pub extSemWait: hipExternalSemaphoreWaitNodeParams,
    pub alloc: hipMemAllocNodeParams,
    pub free: hipMemFreeNodeParams,
}
impl hipGraphDependencyType {
    pub const hipGraphDependencyTypeDefault: hipGraphDependencyType = hipGraphDependencyType(0);
    pub const hipGraphDependencyTypeProgrammatic: hipGraphDependencyType =
        hipGraphDependencyType(1);
}
#[repr(transparent)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipGraphDependencyType(pub ::core::ffi::c_int);
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct hipGraphEdgeData {
    /// This indicates when the dependency is triggered from the upstream node on the
    /// edge. The meaning is specfic to the node type. A value of 0 in all cases
    /// means full completion of the upstream node, with memory visibility to the
    /// downstream node or portion thereof (indicated by to_port). Only kernel nodes
    /// define non-zero ports. A kernel node can use the following output port types:
    /// hipGraphKernelNodePortDefault, hipGraphKernelNodePortProgrammatic, or
    /// hipGraphKernelNodePortLaunchCompletion.
    pub from_port: ::core::ffi::c_uchar,
    /// These bytes are unused and must be zeroed
    pub reserved: [::core::ffi::c_uchar; 5usize],
    /// Currently no node types define non-zero ports. This field must be set to zero.
    pub to_port: ::core::ffi::c_uchar,
    /// This should be populated with a value from hipGraphDependencyType
    pub type_: ::core::ffi::c_uchar,
}
/// Used to specify custom attributes for launching kernels
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Copy, Clone)]
pub struct hipLaunchAttribute_st {
    /// Identifier of the launch attribute
    pub id: hipLaunchAttributeID,
    /// Padding to align the structure to 8 bytes
    pub pad: [::core::ffi::c_char; 4usize],
    pub __bindgen_anon_1: hipLaunchAttribute_st__bindgen_ty_1,
}
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Copy, Clone)]
pub union hipLaunchAttribute_st__bindgen_ty_1 {
    /// Value associated with the launch attribute
    pub val: hipLaunchAttributeValue,
    /// Value associated with the launch attribute
    pub value: hipLaunchAttributeValue,
}
/// Used to specify custom attributes for launching kernels
pub type hipLaunchAttribute = hipLaunchAttribute_st;
/// HIP extensible launch configuration
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct hipLaunchConfig_st {
    /// Grid dimensions
    pub gridDim: dim3,
    /// Block dimensions
    pub blockDim: dim3,
    /// Dynamic shared-memory size per thread block
    pub dynamicSmemBytes: usize,
    /// Stream identifier
    pub stream: hipStream_t,
    /// Attributes list
    pub attrs: *mut hipLaunchAttribute,
    /// Number of attributes
    pub numAttrs: ::core::ffi::c_uint,
}
/// HIP extensible launch configuration
pub type hipLaunchConfig_t = hipLaunchConfig_st;
/// HIP driver extensible launch configuration
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct HIP_LAUNCH_CONFIG_st {
    /// Grid width in blocks
    pub gridDimX: ::core::ffi::c_uint,
    /// Grid height in blocks
    pub gridDimY: ::core::ffi::c_uint,
    /// Grid depth in blocks
    pub gridDimZ: ::core::ffi::c_uint,
    /// Thread block dimension in X
    pub blockDimX: ::core::ffi::c_uint,
    /// Thread block dimension in Y
    pub blockDimY: ::core::ffi::c_uint,
    /// Thread block dimension in Z
    pub blockDimZ: ::core::ffi::c_uint,
    /// Dynamic shared-memory size in bytes per block
    pub sharedMemBytes: ::core::ffi::c_uint,
    /// HIP stream identifier
    pub hStream: hipStream_t,
    /// Attribute list
    pub attrs: *mut hipLaunchAttribute,
    /// Number of attributes
    pub numAttrs: ::core::ffi::c_uint,
}
/// HIP driver extensible launch configuration
pub type HIP_LAUNCH_CONFIG = HIP_LAUNCH_CONFIG_st;
/// Struct representing array memory requirements.
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct hipArrayMemoryRequirements {
    pub alignment: usize,
    pub size: usize,
}
impl hipMemRangeHandleType {
    pub const hipMemRangeHandleTypeDmaBufFd: hipMemRangeHandleType = hipMemRangeHandleType(1);
    pub const hipMemRangeHandleTypeMax: hipMemRangeHandleType = hipMemRangeHandleType(2147483647);
}
#[repr(transparent)]
/// Requested handle type for address range.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipMemRangeHandleType(pub ::core::ffi::c_int);
impl hipMemRangeFlags {
    pub const hipMemRangeFlagDmaBufMappingTypePcie: hipMemRangeFlags = hipMemRangeFlags(1);
    pub const hipMemRangeFlagsMax: hipMemRangeFlags = hipMemRangeFlags(2147483647);
}
#[repr(transparent)]
/// Mem Range Flags used in hipMemGetHandleForAddressRange.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipMemRangeFlags(pub ::core::ffi::c_int);
/// Stream CallBack struct
pub type hipStreamCallback_t = ::std::option::Option<
    unsafe extern "C" fn(
        stream: hipStream_t,
        status: hipError_t,
        userData: *mut ::core::ffi::c_void,
    ),
>;
impl hipDataType {
    pub const HIP_R_32F: hipDataType = hipDataType(0);
    pub const HIP_R_64F: hipDataType = hipDataType(1);
    pub const HIP_R_16F: hipDataType = hipDataType(2);
    pub const HIP_R_8I: hipDataType = hipDataType(3);
    pub const HIP_C_32F: hipDataType = hipDataType(4);
    pub const HIP_C_64F: hipDataType = hipDataType(5);
    pub const HIP_C_16F: hipDataType = hipDataType(6);
    pub const HIP_C_8I: hipDataType = hipDataType(7);
    pub const HIP_R_8U: hipDataType = hipDataType(8);
    pub const HIP_C_8U: hipDataType = hipDataType(9);
    pub const HIP_R_32I: hipDataType = hipDataType(10);
    pub const HIP_C_32I: hipDataType = hipDataType(11);
    pub const HIP_R_32U: hipDataType = hipDataType(12);
    pub const HIP_C_32U: hipDataType = hipDataType(13);
    pub const HIP_R_16BF: hipDataType = hipDataType(14);
    pub const HIP_C_16BF: hipDataType = hipDataType(15);
    pub const HIP_R_4I: hipDataType = hipDataType(16);
    pub const HIP_C_4I: hipDataType = hipDataType(17);
    pub const HIP_R_4U: hipDataType = hipDataType(18);
    pub const HIP_C_4U: hipDataType = hipDataType(19);
    pub const HIP_R_16I: hipDataType = hipDataType(20);
    pub const HIP_C_16I: hipDataType = hipDataType(21);
    pub const HIP_R_16U: hipDataType = hipDataType(22);
    pub const HIP_C_16U: hipDataType = hipDataType(23);
    pub const HIP_R_64I: hipDataType = hipDataType(24);
    pub const HIP_C_64I: hipDataType = hipDataType(25);
    pub const HIP_R_64U: hipDataType = hipDataType(26);
    pub const HIP_C_64U: hipDataType = hipDataType(27);
    pub const HIP_R_8F_E4M3: hipDataType = hipDataType(28);
    pub const HIP_R_8F_E5M2: hipDataType = hipDataType(29);
    pub const HIP_R_8F_UE8M0: hipDataType = hipDataType(30);
    pub const HIP_R_6F_E2M3: hipDataType = hipDataType(31);
    pub const HIP_R_6F_E3M2: hipDataType = hipDataType(32);
    pub const HIP_R_4F_E2M1: hipDataType = hipDataType(33);
    pub const HIP_R_8F_E4M3_FNUZ: hipDataType = hipDataType(1000);
    pub const HIP_R_8F_E5M2_FNUZ: hipDataType = hipDataType(1001);
}
#[repr(transparent)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipDataType(pub ::core::ffi::c_int);
impl hipLibraryPropertyType {
    pub const HIP_LIBRARY_MAJOR_VERSION: hipLibraryPropertyType = hipLibraryPropertyType(0);
    pub const HIP_LIBRARY_MINOR_VERSION: hipLibraryPropertyType = hipLibraryPropertyType(1);
    pub const HIP_LIBRARY_PATCH_LEVEL: hipLibraryPropertyType = hipLibraryPropertyType(2);
}
#[repr(transparent)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipLibraryPropertyType(pub ::core::ffi::c_int);
