/// This algorithm computes the sinusoidal plus stochastic model synthesis from SPS
/// model analysis.
#[allow(dead_code)]
pub struct SpsModelSynth<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> SpsModelSynth<'a, crate::Initialized> {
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
    /// the size of the output FFT frame (full spectrum size)
    pub fn fft_size(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("fftSize", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        SpsModelSynth<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(SpsModelSynth {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> SpsModelSynth<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `magnitudes`: the magnitudes of the sinusoidal peaks
    /// * `phases`: the phases of the sinusoidal peaks
    /// * `frequencies`: the frequencies of the sinusoidal peaks [Hz]
    /// * `stocenv`: the stochastic envelope
    pub fn compute(
        &mut self,
        magnitudes: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
        phases: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
        frequencies: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
        stocenv: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<SpsModelSynthResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("magnitudes", magnitudes)?;
        self.algorithm.set_input("phases", phases)?;
        self.algorithm.set_input("frequencies", frequencies)?;
        self.algorithm.set_input("stocenv", stocenv)?;
        Ok(SpsModelSynthResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a>
for SpsModelSynth<'a, crate::Initialized> {
    type Output = SpsModelSynth<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("SpsModelSynth")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct SpsModelSynthResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> SpsModelSynthResult<'algorithm, 'result> {
    /// Get the `frame` output from the computation result.
    ///
    /// # Description
    ///
    /// the output audio frame of the Sinusoidal Plus Stochastic model
    pub fn frame(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("frame")?)
    }
    /// Get the `sineframe` output from the computation result.
    ///
    /// # Description
    ///
    /// the output audio frame for sinusoidal component
    pub fn sineframe(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("sineframe")?)
    }
    /// Get the `stocframe` output from the computation result.
    ///
    /// # Description
    ///
    /// the output audio frame for stochastic component
    pub fn stocframe(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("stocframe")?)
    }
}
