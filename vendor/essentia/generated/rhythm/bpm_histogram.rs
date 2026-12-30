/// This algorithm analyzes predominant periodicities in a signal given its novelty
/// curve [1] (see NoveltyCurve algorithm) or another onset detection function (see
/// OnsetDetection and OnsetDetectionGlobal). It estimates pulse BPM values and time
/// positions together with a half-wave rectified sinusoid whose peaks represent
/// the pulses present in the audio signal and their magnitudes. The analysis is
/// based on the FFT of the input novelty curve from which salient periodicities are
/// detected by thresholding. Temporal evolution of these periodicities is output
/// in the "tempogram". Candidate BPMs are then detected based on a histogram of the
/// observed periodicities weighted by their energy in the tempogram. The sinusoidal
/// model is constructed based on the observed periodicities and their magnitudes
/// with the estimated overall BPM as a reference.
///
/// The algorithm outputs:
///  - bpm: the mean of the most salient BPM values representing periodicities in
/// the signal (the mean BPM).
///  - bpmCandidates and bpmMagnitudes: list of the most salient BPM values and
/// their magnitudes (intensity). These two outputs can be helpful for taking an
/// alternative decision on estimation of the overall BPM.
///  - tempogram: spectrogram-like representation of the estimated salient
/// periodicities and their intensities over time (per-frame BPM magnitudes). It is
/// useful for detecting tempo variations and visualization of tempo evolution.
///  - frameBpms: list of candidate BPM values at each frame. The candidate values
/// are similar to the mean BPM. If no candidates are found to be similar, the mean
/// value itself is used unless "tempoChange" seconds have triggered a variation
/// in tempo.
///  - ticks: time positions of ticks in seconds.
///  - ticksMagnitude: magnitude of each tick. Higher values correspond to higher
/// probability of correctly identified ticks.
///  - sinusoid: a sinusoidal model of the ticks' positions. The previous outputs
/// are based on detecting peaks of this half-wave rectified sinusoid. This model
/// can be used to obtain ticks using alternative peak detection algorithms if
/// necessary. Beware that the last few ticks may exceed the length of the audio
/// signal due to overlap factors. Therefore, this output should be always checked
/// against the length of audio signal.
///
/// Note:
///  - This algorithm is outdated. For beat tracking it is recommended to use
/// RhythmExtractor2013 algorithm found to perform better than NoveltyCurve with
/// BpmHistogram in evaluations.
///  - The "frameRate" parameter refers to the frame rate at which the novelty curve
/// has been computed. It is equal to the audio sampling rate divided by the hop
/// size at which the signal was processed.
///  - Although the algorithm tries to find beats that fit the mean BPM the best,
/// the tempo is not assumed to be constant unless specified in the corresponding
/// parameter. For this reason and if tempo differs too much from frame to frame,
/// there may be phase discontinuities when constructing the sinusoid which can
/// yield to too many ticks. One can recursively run this algorithm on the sinusoid
/// output until the ticks stabilize. At this point it may be useful to infer a
/// specific BPM and set the constant tempo parameter to true.
///  - Another useful trick is to run the algorithm one time to get an estimation of
/// the mean BPM and re-run it again with a "frameSize" parameter set to a multiple
/// of the mean BPM.
///
/// Quality: outdated (use RhythmExtractor2013 instead, still this algorithm
/// might be useful when working with other onset detection functions apart from
/// NoveltyCurve)
///
/// References:
///   [1] P. Grosche and M. Müller, "A mid-level representation for capturing
///   dominant tempo and pulse information in music recordings," in
///   International Society for Music Information Retrieval Conference
///   (ISMIR’09), 2009, pp. 189–194.
#[allow(dead_code)]
pub struct BpmHistogram<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> BpmHistogram<'a, crate::Initialized> {
    /// Sets the `minBpm` parameter.
    ///
    /// the minimum bpm to consider
    pub fn min_bpm(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("minBpm", value)?;
        Ok(self)
    }
    /// Sets the `bpm` parameter.
    ///
    /// bpm to induce a certain tempo tracking. Zero if unknown
    pub fn bpm(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("bpm", value)?;
        Ok(self)
    }
    /// Sets the `windowType` parameter.
    ///
    /// the window type to be used when computing the FFT
    pub fn window_type(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::String>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("windowType", value)?;
        Ok(self)
    }
    /// Sets the `constantTempo` parameter.
    ///
    /// whether to consider constant tempo. Set to true when inducina specific tempo
    pub fn constant_tempo(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Bool>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("constantTempo", value)?;
        Ok(self)
    }
    /// Sets the `tempoChange` parameter.
    ///
    /// the minimum length to consider a change in tempo as stable [s]
    pub fn tempo_change(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("tempoChange", value)?;
        Ok(self)
    }
    /// Sets the `frameSize` parameter.
    ///
    /// the minimum length to compute the FFT [s]
    pub fn frame_size(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("frameSize", value)?;
        Ok(self)
    }
    /// Sets the `maxBpm` parameter.
    ///
    /// the maximum bpm to consider
    pub fn max_bpm(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("maxBpm", value)?;
        Ok(self)
    }
    /// Sets the `maxPeaks` parameter.
    ///
    /// the number of peaks to be considered at each spectrum
    pub fn max_peaks(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("maxPeaks", value)?;
        Ok(self)
    }
    /// Sets the `overlap` parameter.
    ///
    /// the overlap factor
    pub fn overlap(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("overlap", value)?;
        Ok(self)
    }
    /// Sets the `frameRate` parameter.
    ///
    /// the sampling rate of the novelty curve [frame/s]
    pub fn frame_rate(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("frameRate", value)?;
        Ok(self)
    }
    /// Sets the `zeroPadding` parameter.
    ///
    /// zero padding factor to compute the FFT [s]
    pub fn zero_padding(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("zeroPadding", value)?;
        Ok(self)
    }
    /// Sets the `weightByMagnitude` parameter.
    ///
    /// whether to consider peaks' magnitude when building the histogram
    pub fn weight_by_magnitude(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Bool>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("weightByMagnitude", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        BpmHistogram<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(BpmHistogram {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> BpmHistogram<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `novelty`: the novelty curve
    pub fn compute(
        &mut self,
        novelty: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<BpmHistogramResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("novelty", novelty)?;
        Ok(BpmHistogramResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a> for BpmHistogram<'a, crate::Initialized> {
    type Output = BpmHistogram<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("BpmHistogram")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct BpmHistogramResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> BpmHistogramResult<'algorithm, 'result> {
    /// Get the `ticks` output from the computation result.
    ///
    /// # Description
    ///
    /// time positions of ticks [s]
    pub fn ticks(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("ticks")?)
    }
    /// Get the `ticksMagnitude` output from the computation result.
    ///
    /// # Description
    ///
    /// ticks' strength (magnitude)
    pub fn ticks_magnitude(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("ticksMagnitude")?)
    }
    /// Get the `frameBpms` output from the computation result.
    ///
    /// # Description
    ///
    /// BPM values at each frame
    pub fn frame_bpms(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("frameBpms")?)
    }
    /// Get the `tempogram` output from the computation result.
    ///
    /// # Description
    ///
    /// spectrogram-like representation of tempo over time (frames of BPM magnitudes)
    pub fn tempogram(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::MatrixFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("tempogram")?)
    }
    /// Get the `bpmMagnitudes` output from the computation result.
    ///
    /// # Description
    ///
    /// magnitudes of the most salient BPM values
    pub fn bpm_magnitudes(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("bpmMagnitudes")?)
    }
    /// Get the `sinusoid` output from the computation result.
    ///
    /// # Description
    ///
    /// sinusoid whose peaks indicate tick positions
    pub fn sinusoid(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("sinusoid")?)
    }
    /// Get the `bpmCandidates` output from the computation result.
    ///
    /// # Description
    ///
    /// list of the most salient BPM values
    pub fn bpm_candidates(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("bpmCandidates")?)
    }
    /// Get the `bpm` output from the computation result.
    ///
    /// # Description
    ///
    /// mean BPM of the most salient tempo
    pub fn bpm(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Float>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("bpm")?)
    }
}
