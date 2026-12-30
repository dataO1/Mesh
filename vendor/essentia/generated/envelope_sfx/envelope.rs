/// This algorithm computes the envelope of a signal by applying a non-symmetric
/// lowpass filter on a signal. By default it rectifies the signal, but that is
/// optional.
///
/// References:
///   [1] U. Zölzer, Digital Audio Signal Processing,
///   John Wiley & Sons Ltd, 1997, ch.7
#[allow(dead_code)]
pub struct Envelope<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> Envelope<'a, crate::Initialized> {
    /// Sets the `sampleRate` parameter.
    ///
    /// the audio sampling rate [Hz]
    pub fn sample_rate(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("sampleRate", value)?;
        Ok(self)
    }
    /// Sets the `applyRectification` parameter.
    ///
    /// whether to apply rectification (envelope based on the absolute value of signal)
    pub fn apply_rectification(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Bool>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("applyRectification", value)?;
        Ok(self)
    }
    /// Sets the `attackTime` parameter.
    ///
    /// the attack time of the first order lowpass in the attack phase [ms]
    pub fn attack_time(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("attackTime", value)?;
        Ok(self)
    }
    /// Sets the `releaseTime` parameter.
    ///
    /// the release time of the first order lowpass in the release phase [ms]
    pub fn release_time(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("releaseTime", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<Envelope<'a, crate::Configured>, crate::algorithm::ConfigurationError> {
        Ok(Envelope {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> Envelope<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `signal`: the input signal
    pub fn compute(
        &mut self,
        signal: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<EnvelopeResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("signal", signal)?;
        Ok(EnvelopeResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a> for Envelope<'a, crate::Initialized> {
    type Output = Envelope<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("Envelope")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct EnvelopeResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> EnvelopeResult<'algorithm, 'result> {
    /// Get the `signal` output from the computation result.
    ///
    /// # Description
    ///
    /// the resulting envelope of the signal
    pub fn signal(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("signal")?)
    }
}
