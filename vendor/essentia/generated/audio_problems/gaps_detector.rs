/// This algorithm uses energy and time thresholds to detect gaps in the waveform.
/// A median filter is used to remove spurious silent samples. The power of a
/// small audio region before the detected gaps (prepower) is thresholded to detect
/// intentional pauses as described in [1]. This technique is extended to the region
/// after the gap.
/// The algorithm was designed for a framewise use and returns the start and end
/// timestamps related to the first frame processed. Call configure() or reset() in
/// order to restart the count.
///
/// References:
///   [1] Mühlbauer, R. (2010). Automatic Audio Defect Detection.
#[allow(dead_code)]
pub struct GapsDetector<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> GapsDetector<'a, crate::Initialized> {
    /// Sets the `attackTime` parameter.
    ///
    /// the attack time of the first order lowpass in the attack phase [ms]
    pub fn attack_time(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("attackTime", value)?;
        Ok(self)
    }
    /// Sets the `kernelSize` parameter.
    ///
    /// scalar giving the size of the median filter window. Must be odd
    pub fn kernel_size(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("kernelSize", value)?;
        Ok(self)
    }
    /// Sets the `frameSize` parameter.
    ///
    /// frame size used for the analysis. Should match the input frame size. Otherwise,
    /// an exception will be thrown
    pub fn frame_size(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("frameSize", value)?;
        Ok(self)
    }
    /// Sets the `postpowerTime` parameter.
    ///
    /// time for the postpower calculation [ms]
    pub fn postpower_time(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("postpowerTime", value)?;
        Ok(self)
    }
    /// Sets the `prepowerThreshold` parameter.
    ///
    /// prepower threshold [dB].
    pub fn prepower_threshold(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("prepowerThreshold", value)?;
        Ok(self)
    }
    /// Sets the `maximumTime` parameter.
    ///
    /// time of the maximum gap duration [ms]
    pub fn maximum_time(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("maximumTime", value)?;
        Ok(self)
    }
    /// Sets the `sampleRate` parameter.
    ///
    /// sample rate used for the analysis
    pub fn sample_rate(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("sampleRate", value)?;
        Ok(self)
    }
    /// Sets the `prepowerTime` parameter.
    ///
    /// time for the prepower calculation [ms]
    pub fn prepower_time(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("prepowerTime", value)?;
        Ok(self)
    }
    /// Sets the `minimumTime` parameter.
    ///
    /// time of the minimum gap duration [ms]
    pub fn minimum_time(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("minimumTime", value)?;
        Ok(self)
    }
    /// Sets the `hopSize` parameter.
    ///
    /// hop size used for the analysis
    pub fn hop_size(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("hopSize", value)?;
        Ok(self)
    }
    /// Sets the `releaseTime` parameter.
    ///
    /// the release time of the first order lowpass in the release phase [ms]
    pub fn release_time(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("releaseTime", value)?;
        Ok(self)
    }
    /// Sets the `silenceThreshold` parameter.
    ///
    /// silence threshold [dB]
    pub fn silence_threshold(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("silenceThreshold", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        GapsDetector<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(GapsDetector {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> GapsDetector<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `frame`: the input frame (must be non-empty)
    pub fn compute(
        &mut self,
        frame: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<GapsDetectorResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("frame", frame)?;
        Ok(GapsDetectorResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a> for GapsDetector<'a, crate::Initialized> {
    type Output = GapsDetector<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("GapsDetector")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct GapsDetectorResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> GapsDetectorResult<'algorithm, 'result> {
    /// Get the `starts` output from the computation result.
    ///
    /// # Description
    ///
    /// the start indexes of the detected gaps (if any) in seconds
    pub fn starts(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("starts")?)
    }
    /// Get the `ends` output from the computation result.
    ///
    /// # Description
    ///
    /// the end indexes of the detected gaps (if any) in seconds
    pub fn ends(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("ends")?)
    }
}
