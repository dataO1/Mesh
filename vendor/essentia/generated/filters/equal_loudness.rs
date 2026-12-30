/// This algorithm implements an equal-loudness filter. The human ear does not
/// perceive sounds of all frequencies as having equal loudness, and to account for
/// this, the signal is filtered by an inverted approximation of the equal-loudness
/// curves. Technically, the filter is a cascade of a 10th order Yulewalk filter
/// with a 2nd order Butterworth high pass filter.
///
/// This algorithm depends on the IIR algorithm. Any requirements of the IIR
/// algorithm are imposed for this algorithm. This algorithm is only defined for the
/// sampling rates specified in parameters. It will throw an exception if attempting
/// to configure with any other sampling rate.
///
/// References:
///   [1] Replay Gain - Equal Loudness Filter,
///   http://replaygain.hydrogenaud.io/proposal/equal_loudness.html
#[allow(dead_code)]
pub struct EqualLoudness<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> EqualLoudness<'a, crate::Initialized> {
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
    ) -> Result<
        EqualLoudness<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(EqualLoudness {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> EqualLoudness<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `signal`: the input signal
    pub fn compute(
        &mut self,
        signal: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<EqualLoudnessResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("signal", signal)?;
        Ok(EqualLoudnessResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a>
for EqualLoudness<'a, crate::Initialized> {
    type Output = EqualLoudness<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("EqualLoudness")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct EqualLoudnessResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> EqualLoudnessResult<'algorithm, 'result> {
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
