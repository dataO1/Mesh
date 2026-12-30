/// This algorithm detects the locations of impulsive noises (clicks and pops) on
/// the input audio frame. It relies on LPC coefficients to inverse-filter the audio
/// in order to attenuate the stationary part and enhance the prediction error (or
/// excitation noise)[1]. After this, a matched filter is used to further enhance
/// the impulsive peaks. The detection threshold is obtained from a robust estimate
/// of the excitation noise power [2] plus a parametric gain value.
///
/// References:
/// [1] Vaseghi, S. V., & Rayner, P. J. W. (1990). Detection and suppression
/// of impulsive noise in speech communication systems. IEE Proceedings I
/// (Communications, Speech and Vision), 137(1), 38-46.
/// [2] Vaseghi, S. V. (2008). Advanced digital signal processing and noise
/// reduction. John Wiley & Sons. Page 355
#[allow(dead_code)]
pub struct ClickDetector<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> ClickDetector<'a, crate::Initialized> {
    /// Sets the `order` parameter.
    ///
    /// scalar giving the number of LPCs to use
    pub fn order(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("order", value)?;
        Ok(self)
    }
    /// Sets the `silenceThreshold` parameter.
    ///
    /// threshold to skip silent frames
    pub fn silence_threshold(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("silenceThreshold", value)?;
        Ok(self)
    }
    /// Sets the `hopSize` parameter.
    ///
    /// hop size used for the analysis. This parameter must be set correctly as it
    /// cannot be obtained from the input data
    pub fn hop_size(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("hopSize", value)?;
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
    /// Sets the `detectionThreshold` parameter.
    ///
    /// 'detectionThreshold' the threshold is based on the instant power of the noisy
    /// excitation signal plus detectionThreshold dBs
    pub fn detection_threshold(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("detectionThreshold", value)?;
        Ok(self)
    }
    /// Sets the `powerEstimationThreshold` parameter.
    ///
    /// the noisy excitation is clipped to 'powerEstimationThreshold' times its median.
    pub fn power_estimation_threshold(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("powerEstimationThreshold", value)?;
        Ok(self)
    }
    /// Sets the `frameSize` parameter.
    ///
    /// the expected size of the input audio signal (this is an optional parameter to
    /// optimize memory allocation)
    pub fn frame_size(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("frameSize", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        ClickDetector<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(ClickDetector {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> ClickDetector<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `frame`: the input frame (must be non-empty)
    pub fn compute(
        &mut self,
        frame: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<ClickDetectorResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("frame", frame)?;
        Ok(ClickDetectorResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a>
for ClickDetector<'a, crate::Initialized> {
    type Output = ClickDetector<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("ClickDetector")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct ClickDetectorResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> ClickDetectorResult<'algorithm, 'result> {
    /// Get the `ends` output from the computation result.
    ///
    /// # Description
    ///
    /// ending indexes of the clicks
    pub fn ends(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("ends")?)
    }
    /// Get the `starts` output from the computation result.
    ///
    /// # Description
    ///
    /// starting indexes of the clicks
    pub fn starts(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("starts")?)
    }
}
