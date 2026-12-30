/// This algorithm detects noise bursts in the waveform by thresholding  the peaks
/// of the second derivative. The threshold is computed using an Exponential Moving
/// Average filter over the RMS of the second derivative of the input frame.
#[allow(dead_code)]
pub struct NoiseBurstDetector<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> NoiseBurstDetector<'a, crate::Initialized> {
    /// Sets the `alpha` parameter.
    ///
    /// alpha coefficient for the Exponential Moving Average threshold estimation.
    pub fn alpha(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("alpha", value)?;
        Ok(self)
    }
    /// Sets the `threshold` parameter.
    ///
    /// factor to control the dynamic theshold
    pub fn threshold(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("threshold", value)?;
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
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        NoiseBurstDetector<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(NoiseBurstDetector {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> NoiseBurstDetector<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `frame`: the input frame (must be non-empty)
    pub fn compute(
        &mut self,
        frame: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<NoiseBurstDetectorResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("frame", frame)?;
        Ok(NoiseBurstDetectorResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a>
for NoiseBurstDetector<'a, crate::Initialized> {
    type Output = NoiseBurstDetector<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("NoiseBurstDetector")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct NoiseBurstDetectorResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> NoiseBurstDetectorResult<'algorithm, 'result> {
    /// Get the `indexes` output from the computation result.
    ///
    /// # Description
    ///
    /// indexes of the noisy samples
    pub fn indexes(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("indexes")?)
    }
}
