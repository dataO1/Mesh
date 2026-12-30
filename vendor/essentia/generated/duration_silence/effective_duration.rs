/// This algorithm computes the effective duration of an envelope signal. The
/// effective duration is a measure of the time the signal is perceptually
/// meaningful. This is approximated by the time the envelope is above or equal to
/// a given threshold and is above the -90db noise floor. This measure allows to
/// distinguish percussive sounds from sustained sounds but depends on the signal
/// length.
/// By default, this algorithm uses 40% of the envelope maximum as the threshold
/// which is suited for short sounds. Note, that the 0% thresold corresponds to the
/// duration of signal above -90db noise floor, while the 100% thresold corresponds
/// to the number of times the envelope takes its maximum value.
/// References:
///   [1] G. Peeters, "A large set of audio features for sound description
///   (similarity and classification) in the CUIDADO project," CUIDADO I.S.T.
///   Project Report, 2004
#[allow(dead_code)]
pub struct EffectiveDuration<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> EffectiveDuration<'a, crate::Initialized> {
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
    /// Sets the `thresholdRatio` parameter.
    ///
    /// the ratio of the envelope maximum to be used as the threshold
    pub fn threshold_ratio(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("thresholdRatio", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        EffectiveDuration<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(EffectiveDuration {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> EffectiveDuration<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `signal`: the input signal
    pub fn compute(
        &mut self,
        signal: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<EffectiveDurationResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("signal", signal)?;
        Ok(EffectiveDurationResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a>
for EffectiveDuration<'a, crate::Initialized> {
    type Output = EffectiveDuration<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("EffectiveDuration")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct EffectiveDurationResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> EffectiveDurationResult<'algorithm, 'result> {
    /// Get the `effectiveDuration` output from the computation result.
    ///
    /// # Description
    ///
    /// the effective duration of the signal [s]
    pub fn effective_duration(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Float>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("effectiveDuration")?)
    }
}
