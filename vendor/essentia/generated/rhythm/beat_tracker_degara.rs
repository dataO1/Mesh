/// This algorithm estimates the beat positions given an input signal. It computes
/// 'complex spectral difference' onset detection function and utilizes the beat
/// tracking algorithm (TempoTapDegara) to extract beats [1]. The algorithm works
/// with the optimized settings of 2048/1024 frame/hop size for the computation of
/// the detection function, with its posterior x2 resampling.) While it has a lower
/// accuracy than BeatTrackerMultifeature (see the evaluation results in [2]), its
/// computational speed is significantly higher, which makes reasonable to apply
/// this algorithm for batch processings of large amounts of audio signals.
///
/// Note that the algorithm requires the audio input with the 44100 Hz sampling rate
/// in order to function correctly.
///
/// References:
///   [1] N. Degara, E. A. Rua, A. Pena, S. Torres-Guijarro, M. E. Davies, and
///   M. D. Plumbley, "Reliability-informed beat tracking of musical signals,"
///   IEEE Transactions on Audio, Speech, and Language Processing, vol. 20,
///   no. 1, pp. 290–301, 2012.
///
///   [2] J.R. Zapata, M.E.P. Davies and E. Gómez, "Multi-feature beat tracking,"
///   IEEE Transactions on Audio, Speech, and Language Processing, vol. 22,
///   no. 4, pp. 816-825, 2014.
#[allow(dead_code)]
pub struct BeatTrackerDegara<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> BeatTrackerDegara<'a, crate::Initialized> {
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
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        BeatTrackerDegara<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(BeatTrackerDegara {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> BeatTrackerDegara<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `signal`: the audio input signal
    pub fn compute(
        &mut self,
        signal: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<BeatTrackerDegaraResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("signal", signal)?;
        Ok(BeatTrackerDegaraResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a>
for BeatTrackerDegara<'a, crate::Initialized> {
    type Output = BeatTrackerDegara<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("BeatTrackerDegara")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct BeatTrackerDegaraResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> BeatTrackerDegaraResult<'algorithm, 'result> {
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
}
