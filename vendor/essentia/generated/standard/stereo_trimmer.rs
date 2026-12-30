/// This algorithm extracts a segment of a stereo audio signal given its start and
/// end times.
/// Giving "startTime" greater than "endTime" will raise an exception.
#[allow(dead_code)]
pub struct StereoTrimmer<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> StereoTrimmer<'a, crate::Initialized> {
    /// Sets the `startTime` parameter.
    ///
    /// the start time of the slice you want to extract [s]
    pub fn start_time(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("startTime", value)?;
        Ok(self)
    }
    /// Sets the `endTime` parameter.
    ///
    /// the end time of the slice you want to extract [s]
    pub fn end_time(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("endTime", value)?;
        Ok(self)
    }
    /// Sets the `sampleRate` parameter.
    ///
    /// the sampling rate of the input audio signal [Hz]
    pub fn sample_rate(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("sampleRate", value)?;
        Ok(self)
    }
    /// Sets the `checkRange` parameter.
    ///
    /// check whether the specified time range for a slice fits the size of input signal
    /// (throw exception if not)
    pub fn check_range(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Bool>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("checkRange", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        StereoTrimmer<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(StereoTrimmer {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> StereoTrimmer<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `signal`: the input stereo signal
    pub fn compute(
        &mut self,
        signal: impl crate::data::TryIntoDataContainer<
            crate::phantom::VectorStereoSample,
        >,
    ) -> Result<StereoTrimmerResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("signal", signal)?;
        Ok(StereoTrimmerResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a>
for StereoTrimmer<'a, crate::Initialized> {
    type Output = StereoTrimmer<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("StereoTrimmer")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct StereoTrimmerResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> StereoTrimmerResult<'algorithm, 'result> {
    /// Get the `signal` output from the computation result.
    ///
    /// # Description
    ///
    /// the trimmed stereo signal
    pub fn signal(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorStereoSample>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("signal")?)
    }
}
