/// This algorithm estimates the periods and phases of a periodic signal,
/// represented by a sequence of values of any number of detection functions, such
/// as energy bands, onsets locations, etc. It requires to be sequentially run on a
/// vector of such values ("featuresFrame") for each particular audio frame in order
/// to get estimations related to that frames. The estimations are done for each
/// detection function separately, utilizing the latest "frameHop" frames, including
/// the present one, to compute autocorrelation. Empty estimations will be returned
/// until enough frames are accumulated in the algorithm's buffer.
/// The algorithm uses elements of the following beat-tracking methods:
///  - BeatIt, elaborated by Fabien Gouyon and Simon Dixon (input features) [1]
///  - Multi-comb filter with Rayleigh weighting, Mathew Davies [2]
///
/// Parameter "maxTempo" should be 20bpm larger than "minTempo", otherwise an
/// exception is thrown. The same applies for parameter "frameHop", which should
/// not be greater than numberFrames. If the supplied "tempoHints" did not match any
/// realistic bpm value, an exeception is thrown.
///
/// This algorithm is thought to provide the input for TempoTapTicks algorithm. The
/// "featureFrame" vectors can be formed by Multiplexer algorithm in the case of
/// combining different features.
///
/// Quality: outdated (use TempoTapDegara instead)
///
/// References:
///   [1] F. Gouyon, "A computational approach to rhythm description: Audio
///   features for the computation of rhythm periodicity functions and their use
///   in tempo induction and music content processing," UPF, Barcelona, Spain,
///   2005.
///
///   [2] M. Davies and M. Plumbley, "Causal tempo tracking of audio," in
///   International Symposium on Music Information Retrieval (ISMIR'04), 2004.
#[allow(dead_code)]
pub struct TempoTap<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> TempoTap<'a, crate::Initialized> {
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
    /// Sets the `numberFrames` parameter.
    ///
    /// number of feature frames to buffer on
    pub fn number_frames(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("numberFrames", value)?;
        Ok(self)
    }
    /// Sets the `tempoHints` parameter.
    ///
    /// optional list of initial beat locations, to favor the detection of pre-
    /// determined tempo period and beats alignment [s]
    pub fn tempo_hints(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("tempoHints", value)?;
        Ok(self)
    }
    /// Sets the `minTempo` parameter.
    ///
    /// slowest tempo allowed to be detected [bpm]
    pub fn min_tempo(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("minTempo", value)?;
        Ok(self)
    }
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
    /// Sets the `frameSize` parameter.
    ///
    /// number of audio samples in a frame
    pub fn frame_size(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("frameSize", value)?;
        Ok(self)
    }
    /// Sets the `maxTempo` parameter.
    ///
    /// fastest tempo allowed to be detected [bpm]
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
    ) -> Result<TempoTap<'a, crate::Configured>, crate::algorithm::ConfigurationError> {
        Ok(TempoTap {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> TempoTap<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `features_frame`: input temporal features of a frame
    pub fn compute(
        &mut self,
        features_frame: impl crate::data::TryIntoDataContainer<
            crate::phantom::VectorFloat,
        >,
    ) -> Result<TempoTapResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("features_frame", features_frame)?;
        Ok(TempoTapResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a> for TempoTap<'a, crate::Initialized> {
    type Output = TempoTap<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("TempoTap")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct TempoTapResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> TempoTapResult<'algorithm, 'result> {
    /// Get the `periods` output from the computation result.
    ///
    /// # Description
    ///
    /// list of tempo estimates found for each input feature, in frames
    pub fn periods(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("periods")?)
    }
    /// Get the `phases` output from the computation result.
    ///
    /// # Description
    ///
    /// list of initial phase candidates found for each input feature, in frames
    pub fn phases(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("phases")?)
    }
}
