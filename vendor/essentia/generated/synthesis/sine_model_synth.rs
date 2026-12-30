/// This algorithm computes the sine model synthesis from sine model analysis.
#[allow(dead_code)]
pub struct SineModelSynth<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> SineModelSynth<'a, crate::Initialized> {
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
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        SineModelSynth<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(SineModelSynth {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> SineModelSynth<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `frequencies`: the frequencies of the sinusoidal peaks [Hz]
    /// * `magnitudes`: the magnitudes of the sinusoidal peaks
    /// * `phases`: the phases of the sinusoidal peaks
    pub fn compute(
        &mut self,
        frequencies: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
        magnitudes: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
        phases: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<SineModelSynthResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("frequencies", frequencies)?;
        self.algorithm.set_input("magnitudes", magnitudes)?;
        self.algorithm.set_input("phases", phases)?;
        Ok(SineModelSynthResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a>
for SineModelSynth<'a, crate::Initialized> {
    type Output = SineModelSynth<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("SineModelSynth")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct SineModelSynthResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> SineModelSynthResult<'algorithm, 'result> {
    /// Get the `fft` output from the computation result.
    ///
    /// # Description
    ///
    /// the output FFT frame
    pub fn fft(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorComplex>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("fft")?)
    }
}
