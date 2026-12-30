/// This algorithm computes the Inverse Discrete Cosine Transform of an array.
/// It can be configured to perform the inverse DCT-II form, with the 1/sqrt(2)
/// scaling factor for the first coefficient or the inverse DCT-III form based on
/// the HTK implementation.
///
/// IDCT can be used to compute smoothed Mel Bands. In order to do this:
///   - compute MFCC
///   - smoothedMelBands = 10^(IDCT(MFCC)/20)
/// Note: The second step assumes that 'logType' = 'dbamp' was used to compute
/// MFCCs, otherwise that formula should be changed in order to be consistent.
///
/// Note: The 'inputSize' parameter is only used as an optimization when the
/// algorithm is configured. The IDCT will automatically adjust to the size of any
/// input.
///
/// References:
///   [1] Discrete cosine transform - Wikipedia, the free encyclopedia,
///   http://en.wikipedia.org/wiki/Discrete_cosine_transform
///   [2] HTK book, chapter 5.6 ,
///   http://speech.ee.ntu.edu.tw/homework/DSP_HW2-1/htkbook.pdf
#[allow(dead_code)]
pub struct Idct<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> Idct<'a, crate::Initialized> {
    /// Sets the `inputSize` parameter.
    ///
    /// the size of the input array
    pub fn input_size(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("inputSize", value)?;
        Ok(self)
    }
    /// Sets the `liftering` parameter.
    ///
    /// the liftering coefficient. Use '0' to bypass it
    pub fn liftering(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("liftering", value)?;
        Ok(self)
    }
    /// Sets the `outputSize` parameter.
    ///
    /// the number of output coefficients
    pub fn output_size(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("outputSize", value)?;
        Ok(self)
    }
    /// Sets the `dctType` parameter.
    ///
    /// the DCT type
    pub fn dct_type(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("dctType", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<Idct<'a, crate::Configured>, crate::algorithm::ConfigurationError> {
        Ok(Idct {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> Idct<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `dct`: the discrete cosine transform
    pub fn compute(
        &mut self,
        dct: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<IdctResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("dct", dct)?;
        Ok(IdctResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a> for Idct<'a, crate::Initialized> {
    type Output = Idct<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("IDCT")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct IdctResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> IdctResult<'algorithm, 'result> {
    /// Get the `idct` output from the computation result.
    ///
    /// # Description
    ///
    /// the inverse cosine transform of the input array
    pub fn idct(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("idct")?)
    }
}
