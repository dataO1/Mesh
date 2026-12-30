/// This algorithm extracts the beat positions and estimates their confidence as
/// well as tempo in bpm for an audio signal. The beat locations can be computed
/// using:
///   - 'multifeature', the BeatTrackerMultiFeature algorithm
///   - 'degara', the BeatTrackerDegara algorithm (note that there is no confidence
/// estimation for this method, the output confidence value is always 0)
///
/// See BeatTrackerMultiFeature and BeatTrackerDegara algorithms for more details.
///
/// Note that the algorithm requires the sample rate of the input signal to be 44100
/// Hz in order to work correctly.
#[allow(dead_code)]
pub struct RhythmExtractor2013<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> RhythmExtractor2013<'a, crate::Initialized> {
    /// Sets the `maxTempo` parameter.
    ///
    /// the fastest tempo to detect [bpm]
    pub fn max_tempo(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("maxTempo", value)?;
        Ok(self)
    }
    /// Sets the `method` parameter.
    ///
    /// the method used for beat tracking
    pub fn method(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::String>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("method", value)?;
        Ok(self)
    }
    /// Sets the `minTempo` parameter.
    ///
    /// the slowest tempo to detect [bpm]
    pub fn min_tempo(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("minTempo", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        RhythmExtractor2013<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(RhythmExtractor2013 {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> RhythmExtractor2013<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `signal`: the audio input signal
    pub fn compute(
        &mut self,
        signal: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<RhythmExtractor2013Result<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("signal", signal)?;
        Ok(RhythmExtractor2013Result {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a>
for RhythmExtractor2013<'a, crate::Initialized> {
    type Output = RhythmExtractor2013<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("RhythmExtractor2013")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct RhythmExtractor2013Result<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> RhythmExtractor2013Result<'algorithm, 'result> {
    /// Get the `estimates` output from the computation result.
    ///
    /// # Description
    ///
    /// the list of bpm estimates characterizing the bpm distribution for the signal
    /// [bpm]
    pub fn estimates(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("estimates")?)
    }
    /// Get the `bpmIntervals` output from the computation result.
    ///
    /// # Description
    ///
    /// list of beats interval [s]
    pub fn bpm_intervals(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("bpmIntervals")?)
    }
    /// Get the `confidence` output from the computation result.
    ///
    /// # Description
    ///
    /// confidence with which the ticks are detected (ignore this value if using
    /// 'degara' method)
    pub fn confidence(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Float>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("confidence")?)
    }
    /// Get the `ticks` output from the computation result.
    ///
    /// # Description
    ///
    ///  the estimated tick locations [s]
    pub fn ticks(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("ticks")?)
    }
    /// Get the `bpm` output from the computation result.
    ///
    /// # Description
    ///
    /// the tempo estimation [bpm]
    pub fn bpm(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Float>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("bpm")?)
    }
}
