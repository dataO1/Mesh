/// This algorithm subtracts the sinusoids computed with the sine model analysis
/// from an input audio signal. It ouputs an audio signal.
#[allow(dead_code)]
pub struct SineSubtraction<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> SineSubtraction<'a, crate::Initialized> {
    /// Sets the `fftSize` parameter.
    ///
    /// the size of the FFT internal process (full spectrum size) and output frame.
    /// Minimum twice the hopsize.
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
        SineSubtraction<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(SineSubtraction {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> SineSubtraction<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `frequencies`: the frequencies of the sinusoidal peaks [Hz]
    /// * `frame`: the input audio frame to subtract from
    /// * `magnitudes`: the magnitudes of the sinusoidal peaks
    /// * `phases`: the phases of the sinusoidal peaks
    pub fn compute(
        &mut self,
        frequencies: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
        frame: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
        magnitudes: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
        phases: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<SineSubtractionResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("frequencies", frequencies)?;
        self.algorithm.set_input("frame", frame)?;
        self.algorithm.set_input("magnitudes", magnitudes)?;
        self.algorithm.set_input("phases", phases)?;
        Ok(SineSubtractionResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a>
for SineSubtraction<'a, crate::Initialized> {
    type Output = SineSubtraction<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("SineSubtraction")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct SineSubtractionResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> SineSubtractionResult<'algorithm, 'result> {
    /// Get the `frame` output from the computation result.
    ///
    /// # Description
    ///
    /// the output audio frame
    pub fn frame(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("frame")?)
    }
}
