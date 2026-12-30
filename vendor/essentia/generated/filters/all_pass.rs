/// This algorithm implements a IIR all-pass filter of order 1 or 2. Because of its
/// dependence on IIR, IIR's requirements are inherited.
///
/// References:
///   [1] U. Zölzer, DAFX - Digital Audio Effects, p. 43,
///   John Wiley & Sons, 2002
#[allow(dead_code)]
pub struct AllPass<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> AllPass<'a, crate::Initialized> {
    /// Sets the `bandwidth` parameter.
    ///
    /// the bandwidth of the filter [Hz] (used only for 2nd-order filters)
    pub fn bandwidth(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("bandwidth", value)?;
        Ok(self)
    }
    /// Sets the `cutoffFrequency` parameter.
    ///
    /// the cutoff frequency for the filter [Hz]
    pub fn cutoff_frequency(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("cutoffFrequency", value)?;
        Ok(self)
    }
    /// Sets the `order` parameter.
    ///
    /// the order of the filter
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
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<AllPass<'a, crate::Configured>, crate::algorithm::ConfigurationError> {
        Ok(AllPass {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> AllPass<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `signal`: the input signal
    pub fn compute(
        &mut self,
        signal: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<AllPassResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("signal", signal)?;
        Ok(AllPassResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a> for AllPass<'a, crate::Initialized> {
    type Output = AllPass<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("AllPass")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct AllPassResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> AllPassResult<'algorithm, 'result> {
    /// Get the `signal` output from the computation result.
    ///
    /// # Description
    ///
    /// the filtered signal
    pub fn signal(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("signal")?)
    }
}
