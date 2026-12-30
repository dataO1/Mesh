/// This algorithm computes the Discrete Cosine Transform of an array.
/// It uses the DCT-II form, with the 1/sqrt(2) scaling factor for the first
/// coefficient.
///
/// Note: The 'inputSize' parameter is only used as an optimization when the
/// algorithm is configured. The DCT will automatically adjust to the size of any
/// input.
///
/// References:
///   [1] Discrete cosine transform - Wikipedia, the free encyclopedia,
///   http://en.wikipedia.org/wiki/Discrete_cosine_transform
#[allow(dead_code)]
pub struct Dct<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> Dct<'a, crate::Initialized> {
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
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<Dct<'a, crate::Configured>, crate::algorithm::ConfigurationError> {
        Ok(Dct {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> Dct<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `array`: the input array
    pub fn compute(
        &mut self,
        array: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<DctResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("array", array)?;
        Ok(DctResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a> for Dct<'a, crate::Initialized> {
    type Output = Dct<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("DCT")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct DctResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> DctResult<'algorithm, 'result> {
    /// Get the `dct` output from the computation result.
    ///
    /// # Description
    ///
    /// the discrete cosine transform of the input array
    pub fn dct(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("dct")?)
    }
}
