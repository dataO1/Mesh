/// This algorithm uses LPC and some heuristics to detect discontinuities in an
/// audio signal. [1].
///
/// References:
///   [1] Mühlbauer, R. (2010). Automatic Audio Defect Detection.
#[allow(dead_code)]
pub struct DiscontinuityDetector<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> DiscontinuityDetector<'a, crate::Initialized> {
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
    /// Sets the `energyThreshold` parameter.
    ///
    /// threshold in dB to detect silent subframes
    pub fn energy_threshold(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("energyThreshold", value)?;
        Ok(self)
    }
    /// Sets the `detectionThreshold` parameter.
    ///
    /// 'detectionThreshold' times the standard deviation plus the median of the frame
    /// is used as detection threshold
    pub fn detection_threshold(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("detectionThreshold", value)?;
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
    /// Sets the `subFrameSize` parameter.
    ///
    /// size of the window used to compute silent subframes
    pub fn sub_frame_size(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("subFrameSize", value)?;
        Ok(self)
    }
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
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        DiscontinuityDetector<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(DiscontinuityDetector {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> DiscontinuityDetector<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `frame`: the input frame (must be non-empty)
    pub fn compute(
        &mut self,
        frame: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<DiscontinuityDetectorResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("frame", frame)?;
        Ok(DiscontinuityDetectorResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a>
for DiscontinuityDetector<'a, crate::Initialized> {
    type Output = DiscontinuityDetector<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("DiscontinuityDetector")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct DiscontinuityDetectorResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> DiscontinuityDetectorResult<'algorithm, 'result> {
    /// Get the `discontinuityLocations` output from the computation result.
    ///
    /// # Description
    ///
    /// the index of the detected discontinuities (if any)
    pub fn discontinuity_locations(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("discontinuityLocations")?)
    }
    /// Get the `discontinuityAmplitudes` output from the computation result.
    ///
    /// # Description
    ///
    /// the peak values of the prediction error for the discontinuities (if any)
    pub fn discontinuity_amplitudes(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("discontinuityAmplitudes")?)
    }
}
