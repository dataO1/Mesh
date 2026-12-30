/// This algorithm estimates the beat positions given an input signal. It computes a
/// number of onset detection functions and estimates beat location candidates from
/// them using TempoTapDegara algorithm. Thereafter the best candidates are selected
/// using TempoTapMaxAgreement. The employed detection functions, and the optimal
/// frame/hop sizes used for their computation are:
///   - complex spectral difference (see 'complex' method in OnsetDetection
/// algorithm, 2048/1024 with posterior x2 upsample or the detection function)
///   - energy flux (see 'rms' method in OnsetDetection algorithm, the same
/// settings)
///   - spectral flux in Mel-frequency bands (see 'melflux' method in OnsetDetection
/// algorithm, the same settings)
///   - beat emphasis function (see 'beat_emphasis' method in OnsetDetectionGlobal
/// algorithm, 2048/512)
///   - spectral flux between histogrammed spectrum frames, measured by the modified
/// information gain (see 'infogain' method in OnsetDetectionGlobal algorithm,
/// 2048/512)
///
/// You can follow these guidelines [2] to assess the quality of beats estimation
/// based on the computed confidence value:
///   - [0, 1)      very low confidence, the input signal is hard for the employed
/// candidate beat trackers
///   - [1, 1.5]    low confidence
///   - (1.5, 3.5]  good confidence, accuracy around 80% in AMLt measure
///   - (3.5, 5.32] excellent confidence
///
/// Note that the algorithm requires the audio input with the 44100 Hz sampling rate
/// in order to function correctly.
///
/// References:
///   [1] J. Zapata, M. Davies and E. Gómez, "Multi-feature beat tracker,"
///   IEEE/ACM Transactions on Audio, Speech and Language Processing. 22(4),
///   816-825, 2014
///
///   [2] J.R. Zapata, A. Holzapfel, M.E.P. Davies, J.L. Oliveira, F. Gouyon,
///   "Assigning a confidence threshold on automatic beat annotation in large
///   datasets", International Society for Music Information Retrieval Conference
///   (ISMIR'12), pp. 157-162, 2012
#[allow(dead_code)]
pub struct BeatTrackerMultiFeature<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> BeatTrackerMultiFeature<'a, crate::Initialized> {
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
        BeatTrackerMultiFeature<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(BeatTrackerMultiFeature {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> BeatTrackerMultiFeature<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `signal`: the audio input signal
    pub fn compute(
        &mut self,
        signal: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<BeatTrackerMultiFeatureResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("signal", signal)?;
        Ok(BeatTrackerMultiFeatureResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a>
for BeatTrackerMultiFeature<'a, crate::Initialized> {
    type Output = BeatTrackerMultiFeature<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("BeatTrackerMultiFeature")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct BeatTrackerMultiFeatureResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> BeatTrackerMultiFeatureResult<'algorithm, 'result> {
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
    /// Get the `confidence` output from the computation result.
    ///
    /// # Description
    ///
    /// confidence of the beat tracker [0, 5.32]
    pub fn confidence(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Float>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("confidence")?)
    }
}
