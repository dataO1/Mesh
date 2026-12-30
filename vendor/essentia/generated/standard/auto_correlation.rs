/// This algorithm computes the autocorrelation vector of a signal.
/// It uses the version most commonly used in signal processing, which doesn't
/// remove the mean from the observations.
/// Using the 'generalized' option this algorithm computes autocorrelation as
/// described in [3].
///
/// References:
///   [1] Autocorrelation -- from Wolfram MathWorld,
///   http://mathworld.wolfram.com/Autocorrelation.html
///
///   [2] Autocorrelation - Wikipedia, the free encyclopedia,
///   http://en.wikipedia.org/wiki/Autocorrelation
///
///   [3] Tolonen T., and Karjalainen, M. (2000). A computationally efficient
/// multipitch analysis model.
///   IEEE Transactions on Audio, Speech, and Language Processing, 8(6), 708-716.
///
#[allow(dead_code)]
pub struct AutoCorrelation<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> AutoCorrelation<'a, crate::Initialized> {
    /// Sets the `frequencyDomainCompression` parameter.
    ///
    /// factor at which FFT magnitude is compressed (only used if 'generalized' is set
    /// to true, see [3])
    pub fn frequency_domain_compression(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("frequencyDomainCompression", value)?;
        Ok(self)
    }
    /// Sets the `normalization` parameter.
    ///
    /// type of normalization to compute: either 'standard' (default) or 'unbiased'
    pub fn normalization(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::String>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("normalization", value)?;
        Ok(self)
    }
    /// Sets the `generalized` parameter.
    ///
    /// bool value to indicate whether to compute the 'generalized' autocorrelation as
    /// described in [3]
    pub fn generalized(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Bool>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("generalized", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        AutoCorrelation<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(AutoCorrelation {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> AutoCorrelation<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `array`: the array to be analyzed
    pub fn compute(
        &mut self,
        array: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<AutoCorrelationResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("array", array)?;
        Ok(AutoCorrelationResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a>
for AutoCorrelation<'a, crate::Initialized> {
    type Output = AutoCorrelation<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("AutoCorrelation")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct AutoCorrelationResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> AutoCorrelationResult<'algorithm, 'result> {
    /// Get the `autoCorrelation` output from the computation result.
    ///
    /// # Description
    ///
    /// the autocorrelation vector
    pub fn auto_correlation(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("autoCorrelation")?)
    }
}
