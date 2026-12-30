/// This algorithm splits an audio signal into segments given their start and end
/// times.
///
/// The parameters, "startTimes" and "endTimes" must be coherent. If these
/// parameters differ in size, an exception is thrown. If a particular startTime is
/// larger than its corresponding endTime, an exception is thrown.
#[allow(dead_code)]
pub struct Slicer<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> Slicer<'a, crate::Initialized> {
    /// Sets the `sampleRate` parameter.
    ///
    /// the sampling rate of the audio signal [Hz]
    pub fn sample_rate(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("sampleRate", value)?;
        Ok(self)
    }
    /// Sets the `endTimes` parameter.
    ///
    /// the list of end times for the slices you want to extract
    pub fn end_times(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("endTimes", value)?;
        Ok(self)
    }
    /// Sets the `startTimes` parameter.
    ///
    /// the list of start times for the slices you want to extract
    pub fn start_times(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("startTimes", value)?;
        Ok(self)
    }
    /// Sets the `timeUnits` parameter.
    ///
    /// the units of time of the start and end times
    pub fn time_units(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::String>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("timeUnits", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<Slicer<'a, crate::Configured>, crate::algorithm::ConfigurationError> {
        Ok(Slicer {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> Slicer<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `audio`: the input audio signal
    pub fn compute(
        &mut self,
        audio: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<SlicerResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("audio", audio)?;
        Ok(SlicerResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a> for Slicer<'a, crate::Initialized> {
    type Output = Slicer<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("Slicer")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct SlicerResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> SlicerResult<'algorithm, 'result> {
    /// Get the `frame` output from the computation result.
    ///
    /// # Description
    ///
    /// the frames of the sliced input signal
    pub fn frame(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorVectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("frame")?)
    }
}
