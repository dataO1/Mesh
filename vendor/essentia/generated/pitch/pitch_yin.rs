/// This algorithm estimates the fundamental frequency given the frame of a
/// monophonic music signal. It is an implementation of the Yin algorithm [1] for
/// computations in the time domain.
///
/// An exception is thrown if an empty signal is provided.
///
/// Please note that if "pitchConfidence" is zero, "pitch" is undefined and should
/// not be used for other algorithms.
/// Also note that a null "pitch" is never ouput by the algorithm and that
/// "pitchConfidence" must always be checked out.
///
/// References:
///   [1] De Cheveigné, A., & Kawahara, H. "YIN, a fundamental frequency estimator
///   for speech and music. The Journal of the Acoustical Society of America,
///   111(4), 1917-1930, 2002.
///
///   [2] Pitch detection algorithm - Wikipedia, the free encyclopedia
///   http://en.wikipedia.org/wiki/Pitch_detection_algorithm
#[allow(dead_code)]
pub struct PitchYin<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> PitchYin<'a, crate::Initialized> {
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
    /// Sets the `sampleRate` parameter.
    ///
    /// sampling rate of the input audio [Hz]
    pub fn sample_rate(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("sampleRate", value)?;
        Ok(self)
    }
    /// Sets the `interpolate` parameter.
    ///
    /// enable interpolation
    pub fn interpolate(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Bool>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("interpolate", value)?;
        Ok(self)
    }
    /// Sets the `frameSize` parameter.
    ///
    /// number of samples in the input frame (this is an optional parameter to optimize
    /// memory allocation)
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
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<PitchYin<'a, crate::Configured>, crate::algorithm::ConfigurationError> {
        Ok(PitchYin {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> PitchYin<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `signal`: the input signal frame
    pub fn compute(
        &mut self,
        signal: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<PitchYinResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("signal", signal)?;
        Ok(PitchYinResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a> for PitchYin<'a, crate::Initialized> {
    type Output = PitchYin<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("PitchYin")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct PitchYinResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> PitchYinResult<'algorithm, 'result> {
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
