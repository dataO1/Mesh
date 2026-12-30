/// this algorithm outputs the staring/ending locations of the saturated regions in
/// seconds. Saturated regions are found by means of a tripe criterion:
/// 	 1. samples in a saturated region should have more energy than a given
/// threshold.
/// 	 2. the difference between the samples in a saturated region should be smaller
/// than a given threshold.
/// 	 3. the duration of the saturated region should be longer than a given
/// threshold.
///
/// note: The algorithm was designed for a framewise use and the returned timestamps
/// are related to the first frame processed. Use reset() or configure() to restart
/// the count.
#[allow(dead_code)]
pub struct SaturationDetector<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> SaturationDetector<'a, crate::Initialized> {
    /// Sets the `energyThreshold` parameter.
    ///
    /// mininimum energy of the samples in the saturated regions [dB]
    pub fn energy_threshold(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("energyThreshold", value)?;
        Ok(self)
    }
    /// Sets the `frameSize` parameter.
    ///
    /// expected input frame size
    pub fn frame_size(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("frameSize", value)?;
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
    /// Sets the `differentialThreshold` parameter.
    ///
    /// minimum difference between contiguous samples of the salturated regions
    pub fn differential_threshold(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("differentialThreshold", value)?;
        Ok(self)
    }
    /// Sets the `minimumDuration` parameter.
    ///
    /// minimum duration of the saturated regions [ms]
    pub fn minimum_duration(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("minimumDuration", value)?;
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
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        SaturationDetector<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(SaturationDetector {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> SaturationDetector<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `frame`: the input audio frame
    pub fn compute(
        &mut self,
        frame: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<SaturationDetectorResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("frame", frame)?;
        Ok(SaturationDetectorResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a>
for SaturationDetector<'a, crate::Initialized> {
    type Output = SaturationDetector<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("SaturationDetector")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct SaturationDetectorResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> SaturationDetectorResult<'algorithm, 'result> {
    /// Get the `ends` output from the computation result.
    ///
    /// # Description
    ///
    /// ending times of the detected saturated regions [s]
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
    /// starting times of the detected saturated regions [s]
    pub fn starts(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("starts")?)
    }
}
