/// This algorithm computes the sinusoidal plus residual model synthesis from SPS
/// model analysis.
#[allow(dead_code)]
pub struct SprModelSynth<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> SprModelSynth<'a, crate::Initialized> {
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
        SprModelSynth<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(SprModelSynth {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> SprModelSynth<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `phases`: the phases of the sinusoidal peaks
    /// * `magnitudes`: the magnitudes of the sinusoidal peaks
    /// * `frequencies`: the frequencies of the sinusoidal peaks [Hz]
    /// * `res`: the residual frame
    pub fn compute(
        &mut self,
        phases: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
        magnitudes: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
        frequencies: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
        res: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<SprModelSynthResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("phases", phases)?;
        self.algorithm.set_input("magnitudes", magnitudes)?;
        self.algorithm.set_input("frequencies", frequencies)?;
        self.algorithm.set_input("res", res)?;
        Ok(SprModelSynthResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a>
for SprModelSynth<'a, crate::Initialized> {
    type Output = SprModelSynth<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("SprModelSynth")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct SprModelSynthResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> SprModelSynthResult<'algorithm, 'result> {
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
    /// Get the `resframe` output from the computation result.
    ///
    /// # Description
    ///
    /// the output audio frame for stochastic component
    pub fn resframe(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("resframe")?)
    }
}
