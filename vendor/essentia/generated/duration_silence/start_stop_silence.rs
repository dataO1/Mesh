/// This algorithm outputs the frame at which sound begins and the frame at which
/// sound ends.
///
/// Note: In standard mode the algorithm is to be run iteratively on a sequence
/// of frames. The outputs are updated on each iteration, and the final result is
/// produced at the end of the sequence.
#[allow(dead_code)]
pub struct StartStopSilence<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> StartStopSilence<'a, crate::Initialized> {
    /// Sets the `threshold` parameter.
    ///
    /// the threshold below which average energy is defined as silence [dB]
    pub fn threshold(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("threshold", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        StartStopSilence<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(StartStopSilence {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> StartStopSilence<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `frame`: the input audio frames
    pub fn compute(
        &mut self,
        frame: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<StartStopSilenceResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("frame", frame)?;
        Ok(StartStopSilenceResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a>
for StartStopSilence<'a, crate::Initialized> {
    type Output = StartStopSilence<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("StartStopSilence")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct StartStopSilenceResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> StartStopSilenceResult<'algorithm, 'result> {
    /// Get the `startFrame` output from the computation result.
    ///
    /// # Description
    ///
    /// number of the first non-silent frame
    pub fn start_frame(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Int>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("startFrame")?)
    }
    /// Get the `stopFrame` output from the computation result.
    ///
    /// # Description
    ///
    /// number of the last non-silent frame
    pub fn stop_frame(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Int>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("stopFrame")?)
    }
}
