/// This algorithm computes Linear Predictive Coefficients and associated reflection
/// coefficients of a signal.
///
/// An exception is thrown if the "order" provided is larger than the size of the
/// input signal.
///
/// References:
///   [1] Linear predictive coding - Wikipedia, the free encyclopedia,
///   http://en.wikipedia.org/wiki/Linear_predictive_coding
///
///   [2] J. Makhoul, "Spectral analysis of speech by linear prediction," IEEE
///   Transactions on Audio and Electroacoustics, vol. 21, no. 3, pp. 140–148,
///   1973.
#[allow(dead_code)]
pub struct Lpc<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> Lpc<'a, crate::Initialized> {
    /// Sets the `order` parameter.
    ///
    /// the order of the LPC analysis (typically [8,14])
    pub fn order(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("order", value)?;
        Ok(self)
    }
    /// Sets the `sampleRate` parameter.
    ///
    /// the sampling rate of the audio signal [Hz]
    pub fn sample_rate(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("sampleRate", value)?;
        Ok(self)
    }
    /// Sets the `type` parameter.
    ///
    /// the type of LPC (regular or warped)
    pub fn type_(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::String>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("type", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<Lpc<'a, crate::Configured>, crate::algorithm::ConfigurationError> {
        Ok(Lpc {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> Lpc<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `frame`: the input audio frame
    pub fn compute(
        &mut self,
        frame: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<LpcResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("frame", frame)?;
        Ok(LpcResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a> for Lpc<'a, crate::Initialized> {
    type Output = Lpc<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("LPC")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct LpcResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> LpcResult<'algorithm, 'result> {
    /// Get the `lpc` output from the computation result.
    ///
    /// # Description
    ///
    /// the LPC coefficients
    pub fn lpc(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("lpc")?)
    }
    /// Get the `reflection` output from the computation result.
    ///
    /// # Description
    ///
    /// the reflection coefficients
    pub fn reflection(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("reflection")?)
    }
}
