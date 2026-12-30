/// This algorithm builds the list of ticks from the period and phase candidates
/// given by the TempoTap algorithm.
///
/// Quality: outdated (use TempoTapDegara instead)
///
/// References:
///   [1] F. Gouyon, "A computational approach to rhythm description: Audio
///   features for the computation of rhythm periodicity functions and their use
///   in tempo induction and music content processing," UPF, Barcelona, Spain,
///   2005.
#[allow(dead_code)]
pub struct TempoTapTicks<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> TempoTapTicks<'a, crate::Initialized> {
    /// Sets the `frameHop` parameter.
    ///
    /// number of feature frames separating two evaluations
    pub fn frame_hop(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("frameHop", value)?;
        Ok(self)
    }
    /// Sets the `hopSize` parameter.
    ///
    /// number of audio samples per features
    pub fn hop_size(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("hopSize", value)?;
        Ok(self)
    }
    /// Sets the `sampleRate` parameter.
    ///
    /// sampling rate of the audio signal [Hz]
    pub fn sample_rate(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("sampleRate", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        TempoTapTicks<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(TempoTapTicks {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> TempoTapTicks<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `periods`: tempo period candidates for the current frame, in frames
    /// * `phases`: tempo ticks phase candidates for the current frame, in frames
    pub fn compute(
        &mut self,
        periods: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
        phases: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<TempoTapTicksResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("periods", periods)?;
        self.algorithm.set_input("phases", phases)?;
        Ok(TempoTapTicksResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a>
for TempoTapTicks<'a, crate::Initialized> {
    type Output = TempoTapTicks<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("TempoTapTicks")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct TempoTapTicksResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> TempoTapTicksResult<'algorithm, 'result> {
    /// Get the `matchingPeriods` output from the computation result.
    ///
    /// # Description
    ///
    /// list of matching periods [s]
    pub fn matching_periods(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("matchingPeriods")?)
    }
    /// Get the `ticks` output from the computation result.
    ///
    /// # Description
    ///
    /// the list of resulting ticks [s]
    pub fn ticks(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("ticks")?)
    }
}
