/// This algorithm estimates the fundamental frequency given the spectrum of a
/// monophonic music signal. It is an implementation of YinFFT algorithm [1],
/// which is an optimized version of Yin algorithm for computation in the frequency
/// domain. It is recommended to window the input spectrum with a Hann window. The
/// raw spectrum can be computed with the Spectrum algorithm.
///
/// An exception is thrown if an empty spectrum is provided.
///
/// Please note that if "pitchConfidence" is zero, "pitch" is undefined and should
/// not be used for other algorithms.
/// Also note that a null "pitch" is never ouput by the algorithm and that
/// "pitchConfidence" must always be checked out.
///
/// References:
///   [1] P. M. Brossier, "Automatic Annotation of Musical Audio for Interactive
///   Applications,” QMUL, London, UK, 2007.
///
///   [2] Pitch detection algorithm - Wikipedia, the free encyclopedia
///   http://en.wikipedia.org/wiki/Pitch_detection_algorithm
#[allow(dead_code)]
pub struct PitchYinFft<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> PitchYinFft<'a, crate::Initialized> {
    /// Sets the `frameSize` parameter.
    ///
    /// number of samples in the input spectrum
    pub fn frame_size(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("frameSize", value)?;
        Ok(self)
    }
    /// Sets the `maxFrequency` parameter.
    ///
    /// the maximum allowed frequency [Hz]
    pub fn max_frequency(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("maxFrequency", value)?;
        Ok(self)
    }
    /// Sets the `tolerance` parameter.
    ///
    /// tolerance for peak detection
    pub fn tolerance(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("tolerance", value)?;
        Ok(self)
    }
    /// Sets the `minFrequency` parameter.
    ///
    /// the minimum allowed frequency [Hz]
    pub fn min_frequency(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("minFrequency", value)?;
        Ok(self)
    }
    /// Sets the `interpolate` parameter.
    ///
    /// boolean flag to enable interpolation
    pub fn interpolate(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Bool>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("interpolate", value)?;
        Ok(self)
    }
    /// Sets the `weighting` parameter.
    ///
    /// string to assign a weighting function
    pub fn weighting(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::String>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("weighting", value)?;
        Ok(self)
    }
    /// Sets the `sampleRate` parameter.
    ///
    /// sampling rate of the input spectrum [Hz]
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
        PitchYinFft<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(PitchYinFft {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> PitchYinFft<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `spectrum`: the input spectrum (preferably created with a hann window)
    pub fn compute(
        &mut self,
        spectrum: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<PitchYinFftResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("spectrum", spectrum)?;
        Ok(PitchYinFftResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a> for PitchYinFft<'a, crate::Initialized> {
    type Output = PitchYinFft<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("PitchYinFFT")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct PitchYinFftResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> PitchYinFftResult<'algorithm, 'result> {
    /// Get the `pitch` output from the computation result.
    ///
    /// # Description
    ///
    /// detected pitch [Hz]
    pub fn pitch(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Float>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("pitch")?)
    }
    /// Get the `pitchConfidence` output from the computation result.
    ///
    /// # Description
    ///
    /// confidence with which the pitch was detected [0,1]
    pub fn pitch_confidence(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Float>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("pitchConfidence")?)
    }
}
