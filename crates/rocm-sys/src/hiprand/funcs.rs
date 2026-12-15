use super::types::*;
use crate::hip::*;
use rocm_include::ctype::*;

rocm_include::link! {
    hiprand : "hiprand";
    dev hiprand_ _exists pastey::paste;

    /// Creates a new random number generator.
    ///
    /// Creates a new random number generator of type `rng_type`, and returns it in `generator`. That generator will use GPU to create random numbers.
    ///
    /// Values for `rng_type` are:
    ///
    /// - `HIPRAND_RNG_PSEUDO_DEFAULT`
    /// - `HIPRAND_RNG_PSEUDO_XORWOW`
    /// - `HIPRAND_RNG_PSEUDO_MRG32K3A`
    /// - `HIPRAND_RNG_PSEUDO_MTGP32`
    /// - `HIPRAND_RNG_PSEUDO_MT19937`
    /// - `HIPRAND_RNG_PSEUDO_PHILOX4_32_10`
    /// - `HIPRAND_RNG_QUASI_DEFAULT`
    /// - `HIPRAND_RNG_QUASI_SOBOL32`
    /// - `HIPRAND_RNG_QUASI_SCRAMBLED_SOBOL32`
    /// - `HIPRAND_RNG_QUASI_SOBOL64`
    /// - `HIPRAND_RNG_QUASI_SCRAMBLED_SOBOL64`
    hiprandStatus_t hiprandCreateGenerator(*mut hiprandGenerator_t generator, hiprandRngType_t rng_type);
    /// Creates a new random number generator on host.
    ///
    /// Creates a new random number generator of type `rng_type`, and returns it in `generator`. That generator will use host CPU to create random numbers.
    ///
    /// Values for `rng_type` are:
    ///
    /// - `HIPRAND_RNG_PSEUDO_DEFAULT`
    /// - `HIPRAND_RNG_PSEUDO_XORWOW`
    /// - `HIPRAND_RNG_PSEUDO_MRG32K3A`
    /// - `HIPRAND_RNG_PSEUDO_MTGP32`
    /// - `HIPRAND_RNG_PSEUDO_MT19937`
    /// - `HIPRAND_RNG_PSEUDO_PHILOX4_32_10`
    /// - `HIPRAND_RNG_QUASI_DEFAULT`
    /// - `HIPRAND_RNG_QUASI_SOBOL32`
    /// - `HIPRAND_RNG_QUASI_SCRAMBLED_SOBOL32`
    /// - `HIPRAND_RNG_QUASI_SOBOL64`
    /// - `HIPRAND_RNG_QUASI_SCRAMBLED_SOBOL64`
    hiprandStatus_t hiprandCreateGeneratorHost(*mut hiprandGenerator_t generator, hiprandRngType_t rng_type);
    /// Destroys random number generator.
    ///
    /// Destroys random number generator and frees related memory.
    hiprandStatus_t hiprandDestroyGenerator(hiprandGenerator_t generator);
    /// Generates uniformly distributed 32-bit unsigned integers.
    ///
    /// Generates `n` uniformly distributed 32-bit unsigned integers and saves them to `output_data`.
    ///
    /// Generated numbers are between `0` and `2^32`, including `0` and excluding `2^32`.
    ///
    /// Note: generator must be not be of type `HIPRAND_RNG_QUASI_SOBOL64` or `HIPRAND_RNG_QUASI_SCRAMBLED_SOBOL64`.
    hiprandStatus_t hiprandGenerate(hiprandGenerator_t generator, *mut uint output_data, size_t n);
    /// Generates uniformly distributed 8-bit unsigned integers.
    ///
    /// Generates `n` uniformly distributed 8-bit unsigned integers and saves them to `output_data`.
    ///
    /// Generated numbers are between `0` and `2^8`, including `0` and excluding `2^8`.
    hiprandStatus_t hiprandGenerateChar(hiprandGenerator_t generator, *mut uchar output_data, size_t n);
    /// Generates uniformly distributed 16-bit unsigned integers.
    ///
    /// Generates `n` uniformly distributed 16-bit unsigned integers and saves them to `output_data`.
    ///
    /// Generated numbers are between `0` and `2^16`, including `0` and excluding `2^16`.
    hiprandStatus_t hiprandGenerateShort(hiprandGenerator_t generator, *mut ushort output_data, size_t n);
    /// Generates uniformly distributed 64-bit unsigned integers.
    ///
    /// Generates `n` uniformly distributed 64-bit unsigned integers and saves them to `output_data`.
    ///
    /// Generated numbers are between `0` and `2^64`, including `0` and excluding `2^64`.
    ///
    /// Note: generator must be of type `HIPRAND_RNG_QUASI_SOBOL64` or `HIPRAND_RNG_QUASI_SCRAMBLED_SOBOL64`.
    hiprandStatus_t hiprandGenerateLongLong(hiprandGenerator_t generator, *mut ulonglong output_data, size_t n);
    /// Generates uniformly distributed floats.
    ///
    /// Generates `n` uniformly distributed 32-bit floating-point values and saves them to `output_data`.
    ///
    /// Generated numbers are between `0.0f` and `1.0f`, excluding `0.0f` and including `1.0f`.
    hiprandStatus_t hiprandGenerateUniform(hiprandGenerator_t generator, *mut float output_data, size_t n);
    /// Generates uniformly distributed double-precision floating-point values.
    ///
    /// Generates `n` uniformly distributed 64-bit double-precision floating-point values and saves them to `output_data`.
    ///
    /// Generated numbers are between 0.0 and 1.0, excluding 0.0 and including 1.0.
    ///
    /// Note: When generator is of type: `HIPRAND_RNG_PSEUDO_MRG32K3A`, `HIPRAND_RNG_PSEUDO_MTGP32`, `HIPRAND_RNG_QUASI_SOBOL32`, or `HIPRAND_RNG_QUASI_SCRAMBLED_SOBOL32` then the returned `double` values are generated from only 32 random bits each (one `unsigned int` value per one generated `double`).
    hiprandStatus_t hiprandGenerateUniformDouble(hiprandGenerator_t generator, *mut double output_data, size_t n);
    /// Generates uniformly distributed half-precision floating-point values.
    ///
    /// Generates `n` uniformly distributed 16-bit half-precision floating-point values and saves them to `output_data`.
    ///
    /// Generated numbers are between `0.0` and `1.0`, excluding `0.0` and including `1.0`.
    hiprandStatus_t hiprandGenerateUniformHalf(hiprandGenerator_t generator, *mut half output_data, size_t n);
    /// Generates normally distributed floats.
    ///
    /// Generates `n` normally distributed 32-bit floating-point values and saves them to `output_data`.
    hiprandStatus_t hiprandGenerateNormal(hiprandGenerator_t generator, *mut float output_data, size_t n, float mean, float stddev);
    /// Generates normally distributed doubles.
    ///
    /// Generates `n` normally distributed 64-bit double-precision floating-point numbers and saves them to `output_data`.
    hiprandStatus_t hiprandGenerateNormalDouble(hiprandGenerator_t generator, *mut double output_data, size_t n, double mean, double stddev);
    /// Generates normally distributed halfs.
    ///
    ///Generates `n` normally distributed 16-bit half-precision floating-point numbers and saves them to `output_data`.
    hiprandStatus_t hiprandGenerateNormalHalf(hiprandGenerator_t generator, *mut half output_data, size_t n, half mean, half stddev);
    /// Generates log-normally distributed floats.
    ///
    /// Generates `n` log-normally distributed 32-bit floating-point values and saves them to `output_data`.
    hiprandStatus_t hiprandGenerateLogNormal(hiprandGenerator_t generator, *mut float output_data, size_t n, float mean, float stddev);
    /// Generates log-normally distributed doubles.
    ///
    /// Generates `n` log-normally distributed 64-bit double-precision floating-point values and saves them to `output_data`.
    hiprandStatus_t hiprandGenerateLogNormalDouble(hiprandGenerator_t generator, *mut double output_data, size_t n, double mean, double stddev);
    /// Generates log-normally distributed halfs.
    ///
    /// Generates `n` log-normally distributed 16-bit half-precision floating-point values and saves them to `output_data`.
    hiprandStatus_t hiprandGenerateLogNormalHalf(hiprandGenerator_t generator, *mut half output_data, size_t n, half mean, half stddev);
    /// Generates Poisson-distributed 32-bit unsigned integers.
    ///
    /// Generates `n` Poisson-distributed 32-bit unsigned integers and saves them to `output_data`.
    hiprandStatus_t hiprandGeneratePoisson(hiprandGenerator_t generator, *mut uint output_data, size_t n, double lambda);
    /// Initializes the generator’s state on GPU or host.
    ///
    /// Initializes the generator’s state on GPU or host.
    ///
    /// If `hiprandGenerateSeeds()` was not called for a generator, it will be automatically called by functions which generates random numbers like `hiprandGenerate()`, `hiprandGenerateUniform()`, `hiprandGenerateNormal()` etc.
    hiprandStatus_t hiprandGenerateSeeds(hiprandGenerator_t generator);
    /// Sets the current stream for kernel launches.
    ///
    /// Sets the current stream for all kernel launches of the generator. All functions will use this stream.
    hiprandStatus_t hiprandSetStream(hiprandGenerator_t generator, hipStream_t stream);
    /// Sets the seed of a pseudo-random number generator.
    ///
    /// Sets the seed of the pseudo-random number generator.
    ///
    /// - This operation resets the generator’s internal state.
    /// - This operation does not change the generator’s offset.
    hiprandStatus_t hiprandSetPseudoRandomGeneratorSeed(hiprandGenerator_t generator, ulonglong seed);
    /// Sets the offset of a random number generator.
    ///
    /// Sets the absolute offset of the random number generator.
    ///
    /// - This operation resets the generator’s internal state.
    /// - This operation does not change the generator’s seed.
    ///
    /// Absolute offset cannot be set if generator’s type is `HIPRAND_RNG_PSEUDO_MTGP32` or `HIPRAND_RNG_PSEUDO_MT19937`.
    hiprandStatus_t hiprandSetGeneratorOffset(hiprandGenerator_t generator, ulonglong offset);
    /// Sets the ordering of a random number generator.
    ///
    /// Sets the ordering of the results of a random number generator.
    ///
    /// - This operation resets the generator’s internal state.
    /// - This operation does not change the generator’s seed.
    ///
    /// The ordering choices for pseudorandom sequences are `HIPRAND_ORDERING_PSEUDO_DEFAULT` and `HIPRAND_ORDERING_PSEUDO_LEGACY`. The default ordering is `HIPRAND_ORDERING_PSEUDO_DEFAULT`, which is equal to `HIPRAND_ORDERING_PSEUDO_LEGACY` for now.
    ///
    /// For quasirandom sequences there is only one ordering, `HIPRAND_ORDERING_QUASI_DEFAULT`.
    hiprandStatus_t hiprandSetGeneratorOrdering(hiprandGenerator_t generator, hiprandOrdering_t order);
    /// Set the number of dimensions of a quasi-random number generator.
    ///
    /// Set the number of dimensions of a quasi-random number generator. Supported values of dimensions are 1 to 20000.
    ///
    /// - This operation resets the generator’s internal state.
    /// - This operation does not change the generator’s offset.
    hiprandStatus_t hiprandSetQuasiRandomGeneratorDimensions(hiprandGenerator_t generator, uint dimensions);
    /// Returns the version number of the cuRAND or rocRAND library.
    /// Returns in `version` the version number of the underlying cuRAND or rocRAND library.
    hiprandStatus_t hiprandGetVersion(*mut int version);
    /// Construct the histogram for a Poisson distribution.
    ///
    /// Construct the histogram for the Poisson distribution with lambda `lambda`.
    hiprandStatus_t hiprandCreatePoissonDistribution(double lambda, *mut hiprandDiscreteDistribution_t discrete_distribution);
    /// Destroy the histogram array for a discrete distribution.
    ///
    /// Destroy the histogram array for a discrete distribution created by `hiprandCreatePoissonDistribution`.
    hiprandStatus_t hiprandDestroyDistribution(hiprandDiscreteDistribution_t discrete_distribution);
    /// Retrieves the Sobol 32 direction vector array specified by `set`.
    hiprandStatus_t hiprandGetDirectionVectors32(*mut *mut hiprandDirectionVectors32_t vectors, hiprandDirectionVectorSet_t set);
    /// Retrieves the Sobol 64 direction vector array specified by `set`.
    hiprandStatus_t hiprandGetDirectionVectors64(*mut *mut hiprandDirectionVectors64_t vectors, hiprandDirectionVectorSet_t set);
    /// Retrieves the scramble constants for 32-bit scrambled Sobol generation.
    hiprandStatus_t hiprandGetScrambleConstants32(*mut *const uint constants);
    /// Retrieves the scramble constants for 64-bit scrambled Sobol generation.
    hiprandStatus_t hiprandGetScrambleConstants64(*mut *const ulonglong constants);
}
