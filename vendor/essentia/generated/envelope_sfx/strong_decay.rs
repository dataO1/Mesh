/// This algorithm computes the Strong Decay of an audio signal. The Strong Decay
/// is built from the non-linear combination of the signal energy and the signal
/// temporal centroid, the latter being the balance of the absolute value of the
/// signal. A signal containing a temporal centroid near its start boundary and a
/// strong energy is said to have a strong decay.
///
/// This algorithm returns 0.0 for zero signals (i.e. silence), and throws an
/// exception when the signal's size is less than two as it can't compute its
/// centroid.
///
/// References:
///   [1] F. Gouyon and P. Herrera, "Exploration of techniques for automatic
///   labeling of audio drum tracks instruments," in MOSART: Workshop on Current
///   Directions in Computer Music, 2001.
#[allow(dead_code)]
pub struct StrongDecay<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> StrongDecay<'a, crate::Initialized> {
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
        StrongDecay<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(StrongDecay {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> StrongDecay<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `signal`: the input audio signal
    pub fn compute(
        &mut self,
        signal: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<StrongDecayResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("signal", signal)?;
        Ok(StrongDecayResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a> for StrongDecay<'a, crate::Initialized> {
    type Output = StrongDecay<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("StrongDecay")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct StrongDecayResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> StrongDecayResult<'algorithm, 'result> {
    /// Get the `strongDecay` output from the computation result.
    ///
    /// # Description
    ///
    /// the strong decay
    pub fn strong_decay(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Float>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("strongDecay")?)
    }
}
