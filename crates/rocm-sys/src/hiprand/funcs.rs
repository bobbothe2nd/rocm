use super::types::*;
use crate::hip::*;
use rocm_include::ctype::*;

rocm_include::link! {
    hiprand : "hiprand";
    dev hiprand_ _exists pastey::paste;

    hiprandStatus_t hiprandCreateGenerator(*mut hiprandGenerator_t generator, hiprandRngType_t rng_type);
    hiprandStatus_t hiprandCreateGeneratorHost(*mut hiprandGenerator_t generator, hiprandRngType_t rng_type);
    hiprandStatus_t hiprandDestroyGenerator(hiprandGenerator_t generator);
    hiprandStatus_t hiprandGenerate(hiprandGenerator_t generator, *mut uint output_data, size_t n);
    hiprandStatus_t hiprandGenerateChar(hiprandGenerator_t generator, *mut uchar output_data, size_t n);
    hiprandStatus_t hiprandGenerateShort(hiprandGenerator_t generator, *mut ushort output_data, size_t n);
    hiprandStatus_t hiprandGenerateLongLong(hiprandGenerator_t generator, *mut ulonglong output_data, size_t n);
    hiprandStatus_t hiprandGenerateUniform(hiprandGenerator_t generator, *mut float output_data, size_t n);
    hiprandStatus_t hiprandGenerateUniformDouble(hiprandGenerator_t generator, *mut double output_data, size_t n);
    hiprandStatus_t hiprandGenerateUniformHalf(hiprandGenerator_t generator, *mut half output_data, size_t n);
    hiprandStatus_t hiprandGenerateNormal(hiprandGenerator_t generator, *mut float output_data, size_t n, float mean, float stddev);
    hiprandStatus_t hiprandGenerateNormalDouble(hiprandGenerator_t generator, *mut double output_data, size_t n, double mean, double stddev);
    hiprandStatus_t hiprandGenerateNormalHalf(hiprandGenerator_t generator, *mut half output_data, size_t n, half mean, half stddev);
    hiprandStatus_t hiprandGenerateLogNormal(hiprandGenerator_t generator, *mut float output_data, size_t n, float mean, float stddev);
    hiprandStatus_t hiprandGenerateLogNormalDouble(hiprandGenerator_t generator, *mut double output_data, size_t n, double mean, double stddev);
    hiprandStatus_t hiprandGenerateLogNormalHalf(hiprandGenerator_t generator, *mut half output_data, size_t n, half mean, half stddev);
    hiprandStatus_t hiprandGeneratePoisson(hiprandGenerator_t generator, *mut uint output_data, size_t n, double lambda);
    hiprandStatus_t hiprandGenerateSeeds(hiprandGenerator_t generator);
    hiprandStatus_t hiprandSetStream(hiprandGenerator_t generator, hipStream_t stream);
    hiprandStatus_t hiprandSetPseudoRandomGeneratorSeed(hiprandGenerator_t generator, ulonglong seed);
    hiprandStatus_t hiprandSetGeneratorOffset(hiprandGenerator_t generator, ulonglong offset);
    hiprandStatus_t hiprandSetGeneratorOrdering(hiprandGenerator_t generator, hiprandOrdering_t order);
    hiprandStatus_t hiprandSetQuasiRandomGeneratorDimensions(hiprandGenerator_t generator, uint dimensions);
    hiprandStatus_t hiprandGetVersion(*mut int version);
    hiprandStatus_t hiprandCreatePoissonDistribution(double lambda, *mut hiprandDiscreteDistribution_t discrete_distribution);
    hiprandStatus_t hiprandDestroyDistribution(hiprandDiscreteDistribution_t discrete_distribution);
    hiprandStatus_t hiprandGetDirectionVectors32(*mut *mut hiprandDirectionVectors32_t vectors, hiprandDirectionVectorSet_t set);
    hiprandStatus_t hiprandGetDirectionVectors64(*mut *mut hiprandDirectionVectors64_t vectors, hiprandDirectionVectorSet_t set);
    hiprandStatus_t hiprandGetScrambleConstants32(*mut *const uint constants);
    hiprandStatus_t hiprandGetScrambleConstants64(*mut *const ulonglong constants);
}
