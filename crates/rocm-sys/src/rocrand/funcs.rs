use super::types::*;
use crate::hip::*;
use rocm_include::ctype::*;

rocm_include::link! {
    rocrand : "rocrand";
    dev rocrand_ _exists pastey::paste;

    /// Creates a new random number generator.
    rocrand_status rocrand_create_generator(*mut rocrand_generator generator, rocrand_rng_type rng_type);
    /// Creates a new host random number generator.
    rocrand_status rocrand_create_generator_host(*mut rocrand_generator generator, rocrand_rng_type rng_type);
    /// Destroys random number generator.
    rocrand_status rocrand_create_generator_host_blocking(*mut rocrand_generator generator, rocrand_rng_type rng_type);
    /// Generates uniformly distributed 32-bit unsigned integers.
    rocrand_status rocrand_destroy_generator(rocrand_generator generator);
    /// Generates uniformly distributed 64-bit unsigned integers.
    rocrand_status rocrand_generate(rocrand_generator generator, *mut uint output_data, size_t n);
    /// Generates uniformly distributed 8-bit unsigned integers.
    rocrand_status rocrand_generate_long_long(rocrand_generator generator, *mut ulonglong output_data, size_t n);
    /// Generates uniformly distributed 16-bit unsigned integers.
    rocrand_status rocrand_generate_char(rocrand_generator generator, *mut uchar output_data, size_t n);
    /// Generates uniformly distributed `float` values.
    rocrand_status rocrand_generate_short(rocrand_generator generator, *mut ushort output_data, size_t n);
    /// Generates uniformly distributed double-precision floating-point values.
    rocrand_status rocrand_generate_uniform_double(rocrand_generator generator, *mut double output_data, size_t n);
    /// Generates uniformly distributed half-precision floating-point values.
    rocrand_status rocrand_generate_uniform_half(rocrand_generator generator, *mut half output_data, size_t n);
    /// Generates normally distributed `float` values.
    rocrand_status rocrand_generate_normal(rocrand_generator generator, *mut float output_data, size_t n, float mean, float stddev);
    /// Generates normally distributed `double` values.
    rocrand_status rocrand_generate_normal_double(rocrand_generator generator, *mut double output_data, size_t n, double mean, double stddev);
    /// Generates normally distributed `half` values.
    rocrand_status rocrand_generate_normal_half(rocrand_generator generator, *mut half output_data, size_t n, half mean, half stddev);
    /// Generates log-normally distributed `float` values.
    rocrand_status rocrand_generate_log_normal(rocrand_generator generator, *mut float output_data, size_t n, float mean, float stddev);
    /// Generates log-normally distributed `double` values.
    rocrand_status rocrand_generate_log_normal_double(rocrand_generator generator, *mut double output_data, size_t n, double mean, double stddev);
    /// Generates log-normally distributed `half` values.
    rocrand_status rocrand_generate_log_normal_half(rocrand_generator generator, *mut half output_data, size_t n, half mean, half stddev);
    /// Generates Poisson-distributed 32-bit unsigned integers.
    rocrand_status rocrand_generate_poisson(rocrand_generator generator, *mut uint output_data, size_t n, double lambda);
    /// Initializes the generator's state on GPU or host.
    rocrand_status rocrand_initialize_generator(rocrand_generator generator);
    /// Sets the current stream for kernel launches.
    rocrand_status rocrand_set_stream(rocrand_generator generator, hipStream_t stream);
    /// Sets the seed of a pseudo-random number generator.
    rocrand_status rocrand_set_seed(rocrand_generator generator, ulonglong seed);
    /// Sets the seeds of a pseudo-random number generator.
    rocrand_status rocrand_set_seed_uint4(rocrand_generator generator, uint4 seed);
    /// Sets the offset of a random number generator.
    rocrand_status rocrand_set_offset(rocrand_generator generator, ulonglong offset);
    /// Sets the ordering of a random number generator.
    rocrand_status rocrand_set_ordering(rocrand_generator generator, rocrand_ordering order);
    /// Set the number of dimensions of a quasi-random number generator.
    rocrand_status rocrand_set_quasi_random_generator_dimensions(rocrand_generator generator, uint dimensions);
    /// Returns the version number of the library.
    rocrand_status rocrand_get_version(*mut int version);
    /// Construct the histogram for a Poisson distribution.
    rocrand_status rocrand_create_poisson_distribution(double lambda, *mut rocrand_discrete_distribution discrete_distribution);
    /// Construct the histogram for a custom discrete distribution.
    rocrand_status rocrand_create_discrete_distribution(*const double probabilities, uint size, uint offset, *mut rocrand_discrete_distribution discrete_distribution);
    /// Destroy the histogram array for a discrete distribution.
    rocrand_status rocrand_destroy_discrete_distribution(rocrand_discrete_distribution discrete_distribution);
    /// Get the vector for 32-bit (scrambled-)sobol generation.
    rocrand_status rocrand_get_direction_vectors32(*mut *const uint vectors, rocrand_direction_vector_set set);
    /// Get the vector for 64-bit (scrambled-)sobol generation.
    rocrand_status rocrand_get_direction_vectors64(*mut *const ulonglong vectors, rocrand_direction_vector_set set);
    /// Get the scramble constants for 32-bit scrambled sobol generation.
    rocrand_status rocrand_get_scramble_constants32(*mut *const uint constants);
    /// Get the scramble constants for 64-bit scrambled sobol generation.
    rocrand_status rocrand_get_scramble_constants64(*mut *const ulonglong constants);
}
