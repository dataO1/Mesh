/// This algorithm computes the stochastic model synthesis. It generates the noisy
/// spectrum from a resampled spectral envelope of the stochastic component.
///
/// References:
///   https://github.com/MTG/sms-tools
///   http://mtg.upf.edu/technologies/sms
#[allow(dead_code)]
pub struct StochasticModelSynth<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> StochasticModelSynth<'a, crate::Initialized> {
    /// Sets the `hopSize` parameter.
    ///
    /// the hop size between frames
    pub fn hop_size(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("hopSize", value)?;
        Ok(self)
    }
    /// Sets the `stocf` parameter.
    ///
    /// decimation factor used for the stochastic approximation
    pub fn stocf(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("stocf", value)?;
        Ok(self)
    }
    /// Sets the `fftSize` parameter.
    ///
    /// the size of the internal FFT size (full spectrum size)
    pub fn fft_size(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("fftSize", value)?;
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
    ) -> Result<
        StochasticModelSynth<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(StochasticModelSynth {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> StochasticModelSynth<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `stocenv`: the stochastic envelope input
    pub fn compute(
        &mut self,
        stocenv: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<StochasticModelSynthResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("stocenv", stocenv)?;
        Ok(StochasticModelSynthResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a>
for StochasticModelSynth<'a, crate::Initialized> {
    type Output = StochasticModelSynth<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("StochasticModelSynth")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct StochasticModelSynthResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> StochasticModelSynthResult<'algorithm, 'result> {
    /// Get the `frame` output from the computation result.
    ///
    /// # Description
    ///
    /// the output frame
    pub fn frame(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("frame")?)
    }
}
