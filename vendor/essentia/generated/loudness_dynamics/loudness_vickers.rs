/// This algorithm computes Vickers's loudness of an audio signal. Currently, this
/// algorithm only works for signals with a 44100Hz sampling rate. This algorithm
/// is meant to be given frames of audio as input (not entire audio signals). The
/// algorithm described in the paper performs a weighted average of the loudness
/// value computed for each of the given frames, this step is left as a post
/// processing step and is not performed by this algorithm.
///
/// References:
///   [1] E. Vickers, "Automatic Long-term Loudness and Dynamics Matching," in
///   The 111th AES Convention, 2001.
#[allow(dead_code)]
pub struct LoudnessVickers<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> LoudnessVickers<'a, crate::Initialized> {
    /// Sets the `sampleRate` parameter.
    ///
    /// the audio sampling rate of the input signal which is used to create the weight
    /// vector [Hz] (currently, this algorithm only works on signals with a sampling
    /// rate of 44100Hz)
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
        LoudnessVickers<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(LoudnessVickers {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> LoudnessVickers<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `signal`: the input signal
    pub fn compute(
        &mut self,
        signal: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<LoudnessVickersResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("signal", signal)?;
        Ok(LoudnessVickersResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a>
for LoudnessVickers<'a, crate::Initialized> {
    type Output = LoudnessVickers<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("LoudnessVickers")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct LoudnessVickersResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> LoudnessVickersResult<'algorithm, 'result> {
    /// Get the `loudness` output from the computation result.
    ///
    /// # Description
    ///
    /// the Vickers loudness [dB]
    pub fn loudness(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Float>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("loudness")?)
    }
}
