/// This algorithm computes the number of onsets per second and their position in
/// time for an audio signal. Onset detection functions are computed using both
/// high frequency content and complex-domain methods available in OnsetDetection
/// algorithm. See OnsetDetection for more information.
/// Please note that due to a dependence on the Onsets algorithm, this algorithm is
/// only valid for audio signals with a sampling rate of 44100Hz.
/// This algorithm throws an exception if the input signal is empty.
#[allow(dead_code)]
pub struct OnsetRate<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> OnsetRate<'a, crate::Initialized> {
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<OnsetRate<'a, crate::Configured>, crate::algorithm::ConfigurationError> {
        Ok(OnsetRate {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> OnsetRate<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `signal`: the input signal
    pub fn compute(
        &mut self,
        signal: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<OnsetRateResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("signal", signal)?;
        Ok(OnsetRateResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a> for OnsetRate<'a, crate::Initialized> {
    type Output = OnsetRate<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("OnsetRate")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct OnsetRateResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> OnsetRateResult<'algorithm, 'result> {
    /// Get the `onsets` output from the computation result.
    ///
    /// # Description
    ///
    /// the positions of detected onsets [s]
    pub fn onsets(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("onsets")?)
    }
    /// Get the `onsetRate` output from the computation result.
    ///
    /// # Description
    ///
    /// the number of onsets per second
    pub fn onset_rate(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Float>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("onsetRate")?)
    }
}
