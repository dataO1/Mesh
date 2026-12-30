/// This algorithm computes the cross-correlation vector of two signals. It accepts
/// 2 parameters, minLag and maxLag which define the range of the computation of
/// the innerproduct.
///
/// An exception is thrown if "minLag" is larger than "maxLag". An exception is also
/// thrown if the input vectors are empty.
///
/// References:
///   [1] Cross-correlation - Wikipedia, the free encyclopedia,
///   http://en.wikipedia.org/wiki/Cross-correlation
#[allow(dead_code)]
pub struct CrossCorrelation<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> CrossCorrelation<'a, crate::Initialized> {
    /// Sets the `maxLag` parameter.
    ///
    /// the maximum lag to be computed between the two vectors
    pub fn max_lag(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("maxLag", value)?;
        Ok(self)
    }
    /// Sets the `minLag` parameter.
    ///
    /// the minimum lag to be computed between the two vectors
    pub fn min_lag(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("minLag", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        CrossCorrelation<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(CrossCorrelation {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> CrossCorrelation<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `array_y`: the second input array
    /// * `array_x`: the first input array
    pub fn compute(
        &mut self,
        array_y: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
        array_x: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<CrossCorrelationResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("array_y", array_y)?;
        self.algorithm.set_input("array_x", array_x)?;
        Ok(CrossCorrelationResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a>
for CrossCorrelation<'a, crate::Initialized> {
    type Output = CrossCorrelation<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("CrossCorrelation")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct CrossCorrelationResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> CrossCorrelationResult<'algorithm, 'result> {
    /// Get the `crossCorrelation` output from the computation result.
    ///
    /// # Description
    ///
    /// the cross-correlation vector between the two input arrays (its size is equal to
    /// maxLag - minLag + 1)
    pub fn cross_correlation(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("crossCorrelation")?)
    }
}
