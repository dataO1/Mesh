/// This algorithm computes the Replay Gain loudness value of an audio signal. The
/// algorithm is described in detail in [1]. The value returned is the 'standard'
/// ReplayGain value, not the value with 6dB preamplification as computed by lame,
/// mp3gain, vorbisgain, and all widely used ReplayGain programs.
///
/// This algorithm is only defined for input signals which size is larger than
/// 0.05ms, otherwise an exception will be thrown.
///
/// As a pre-processing step, the algorithm applies equal-loudness filtering to the
/// input signal. This is always done in the standard mode, but it can be turned
/// off in the streaming mode, which is useful in the case one already has an equal-
/// loudness filtered signal.
///
/// References:
///   [1] ReplayGain 1.0 specification, https://wiki.hydrogenaud.io/index.php?
/// title=ReplayGain_1.0_specification
#[allow(dead_code)]
pub struct ReplayGain<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> ReplayGain<'a, crate::Initialized> {
    /// Sets the `sampleRate` parameter.
    ///
    /// the sampling rate of the input audio signal [Hz]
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
    ) -> Result<
        ReplayGain<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(ReplayGain {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> ReplayGain<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `signal`: the input audio signal (must be longer than 0.05ms)
    pub fn compute(
        &mut self,
        signal: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<ReplayGainResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("signal", signal)?;
        Ok(ReplayGainResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a> for ReplayGain<'a, crate::Initialized> {
    type Output = ReplayGain<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("ReplayGain")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct ReplayGainResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> ReplayGainResult<'algorithm, 'result> {
    /// Get the `replayGain` output from the computation result.
    ///
    /// # Description
    ///
    /// the distance to the suitable average replay level (~-31dbB) defined by SMPTE
    /// [dB]
    pub fn replay_gain(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Float>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("replayGain")?)
    }
}
