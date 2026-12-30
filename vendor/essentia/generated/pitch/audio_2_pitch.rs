/// This algorithm computes pitch with various pitch algorithms, specifically
/// targeted for real-time pitch detection on audio signals. The algorithm
/// internally uses pitch estimation with PitchYin (pitchyin) and PitchYinFFT
/// (pitchyinfft).
#[allow(dead_code)]
pub struct Audio2Pitch<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> Audio2Pitch<'a, crate::Initialized> {
    /// Sets the `minFrequency` parameter.
    ///
    /// minimum frequency to detect in Hz
    pub fn min_frequency(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("minFrequency", value)?;
        Ok(self)
    }
    /// Sets the `maxFrequency` parameter.
    ///
    /// maximum frequency to detect in Hz
    pub fn max_frequency(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("maxFrequency", value)?;
        Ok(self)
    }
    /// Sets the `tolerance` parameter.
    ///
    /// sets tolerance for peak detection on pitch algorithm
    pub fn tolerance(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("tolerance", value)?;
        Ok(self)
    }
    /// Sets the `sampleRate` parameter.
    ///
    /// sample rate of incoming audio frames
    pub fn sample_rate(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("sampleRate", value)?;
        Ok(self)
    }
    /// Sets the `pitchAlgorithm` parameter.
    ///
    /// pitch algorithm to use
    pub fn pitch_algorithm(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::String>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("pitchAlgorithm", value)?;
        Ok(self)
    }
    /// Sets the `loudnessThreshold` parameter.
    ///
    /// loudness level above/below which note ON/OFF start to be considered, in decibels
    pub fn loudness_threshold(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("loudnessThreshold", value)?;
        Ok(self)
    }
    /// Sets the `frameSize` parameter.
    ///
    /// size of input frame in samples
    pub fn frame_size(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("frameSize", value)?;
        Ok(self)
    }
    /// Sets the `pitchConfidenceThreshold` parameter.
    ///
    /// level of pitch confidence above/below which note ON/OFF start to be considered
    pub fn pitch_confidence_threshold(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("pitchConfidenceThreshold", value)?;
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
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        Audio2Pitch<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(Audio2Pitch {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> Audio2Pitch<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `frame`: the input frame to analyse
    pub fn compute(
        &mut self,
        frame: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<Audio2PitchResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("frame", frame)?;
        Ok(Audio2PitchResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a> for Audio2Pitch<'a, crate::Initialized> {
    type Output = Audio2Pitch<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("Audio2Pitch")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct Audio2PitchResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> Audio2PitchResult<'algorithm, 'result> {
    /// Get the `voiced` output from the computation result.
    ///
    /// # Description
    ///
    /// voiced frame categorization, 1 for voiced and 0 for unvoiced frame
    pub fn voiced(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Int>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("voiced")?)
    }
    /// Get the `pitch` output from the computation result.
    ///
    /// # Description
    ///
    /// detected pitch in Hz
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
    /// confidence of detected pitch (from 0.0 to 1.0)
    pub fn pitch_confidence(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Float>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("pitchConfidence")?)
    }
    /// Get the `loudness` output from the computation result.
    ///
    /// # Description
    ///
    /// detected loudness in decibels
    pub fn loudness(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Float>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("loudness")?)
    }
}
