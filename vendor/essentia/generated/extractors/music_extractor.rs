/// This algorithm is a wrapper for Music Extractor. See documentation for
/// 'essentia_streaming_extractor_music'.
#[allow(dead_code)]
pub struct MusicExtractor<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> MusicExtractor<'a, crate::Initialized> {
    /// Sets the `loudnessFrameSize` parameter.
    ///
    /// the frame size for computing average loudness
    pub fn loudness_frame_size(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("loudnessFrameSize", value)?;
        Ok(self)
    }
    /// Sets the `tonalSilentFrames` parameter.
    ///
    /// whether to [keep/drop/add noise to] silent frames for computing tonal features
    pub fn tonal_silent_frames(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::String>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("tonalSilentFrames", value)?;
        Ok(self)
    }
    /// Sets the `analysisSampleRate` parameter.
    ///
    /// the analysis sampling rate of the audio signal [Hz]
    pub fn analysis_sample_rate(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("analysisSampleRate", value)?;
        Ok(self)
    }
    /// Sets the `chromaprintDuration` parameter.
    ///
    /// the amount of time from the beginning used to compute the Chromaprint. 0 to use
    /// the full audio length [s]
    pub fn chromaprint_duration(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("chromaprintDuration", value)?;
        Ok(self)
    }
    /// Sets the `tonalHopSize` parameter.
    ///
    /// the hop size for computing tonal features
    pub fn tonal_hop_size(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("tonalHopSize", value)?;
        Ok(self)
    }
    /// Sets the `tonalStats` parameter.
    ///
    /// the statistics to compute for tonal features
    pub fn tonal_stats(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::VectorString>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("tonalStats", value)?;
        Ok(self)
    }
    /// Sets the `lowlevelSilentFrames` parameter.
    ///
    /// whether to [keep/drop/add noise to] silent frames for computing low-level
    /// features
    pub fn lowlevel_silent_frames(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::String>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("lowlevelSilentFrames", value)?;
        Ok(self)
    }
    /// Sets the `rhythmMethod` parameter.
    ///
    /// the method used for beat tracking
    pub fn rhythm_method(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::String>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("rhythmMethod", value)?;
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
    /// Sets the `mfccStats` parameter.
    ///
    /// the statistics to compute for MFCC features
    pub fn mfcc_stats(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::VectorString>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("mfccStats", value)?;
        Ok(self)
    }
    /// Sets the `rhythmMinTempo` parameter.
    ///
    /// the slowest tempo to detect [bpm]
    pub fn rhythm_min_tempo(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("rhythmMinTempo", value)?;
        Ok(self)
    }
    /// Sets the `lowlevelWindowType` parameter.
    ///
    /// the window type for computing low-level features
    pub fn lowlevel_window_type(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::String>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("lowlevelWindowType", value)?;
        Ok(self)
    }
    /// Sets the `lowlevelZeroPadding` parameter.
    ///
    /// zero padding factor for computing low-level features
    pub fn lowlevel_zero_padding(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("lowlevelZeroPadding", value)?;
        Ok(self)
    }
    /// Sets the `lowlevelStats` parameter.
    ///
    /// the statistics to compute for low-level features
    pub fn lowlevel_stats(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::VectorString>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("lowlevelStats", value)?;
        Ok(self)
    }
    /// Sets the `lowlevelFrameSize` parameter.
    ///
    /// the frame size for computing low-level features
    pub fn lowlevel_frame_size(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("lowlevelFrameSize", value)?;
        Ok(self)
    }
    /// Sets the `rhythmMaxTempo` parameter.
    ///
    /// the fastest tempo to detect [bpm]
    pub fn rhythm_max_tempo(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("rhythmMaxTempo", value)?;
        Ok(self)
    }
    /// Sets the `rhythmStats` parameter.
    ///
    /// the statistics to compute for rhythm features
    pub fn rhythm_stats(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::VectorString>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("rhythmStats", value)?;
        Ok(self)
    }
    /// Sets the `tonalFrameSize` parameter.
    ///
    /// the frame size for computing tonal features
    pub fn tonal_frame_size(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("tonalFrameSize", value)?;
        Ok(self)
    }
    /// Sets the `profile` parameter.
    ///
    /// profile filename. If specified, default parameter values are overwritten by
    /// values in the profile yaml file. If not specified (empty string), use values
    /// configured by user like in other normal algorithms
    pub fn profile(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::String>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("profile", value)?;
        Ok(self)
    }
    /// Sets the `chromaprintCompute` parameter.
    ///
    /// compute the Chromaprint
    pub fn chromaprint_compute(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Bool>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("chromaprintCompute", value)?;
        Ok(self)
    }
    /// Sets the `gfccStats` parameter.
    ///
    /// the statistics to compute for GFCC features
    pub fn gfcc_stats(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::VectorString>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("gfccStats", value)?;
        Ok(self)
    }
    /// Sets the `lowlevelHopSize` parameter.
    ///
    /// the hop size for computing low-level features
    pub fn lowlevel_hop_size(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("lowlevelHopSize", value)?;
        Ok(self)
    }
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
    /// Sets the `tonalWindowType` parameter.
    ///
    /// the window type for computing tonal features
    pub fn tonal_window_type(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::String>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("tonalWindowType", value)?;
        Ok(self)
    }
    /// Sets the `loudnessHopSize` parameter.
    ///
    /// the hop size for computing average loudness
    pub fn loudness_hop_size(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("loudnessHopSize", value)?;
        Ok(self)
    }
    /// Sets the `requireMbid` parameter.
    ///
    /// ignore audio files without musicbrainz recording id tag (throw exception)
    pub fn require_mbid(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Bool>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("requireMbid", value)?;
        Ok(self)
    }
    /// Sets the `tonalZeroPadding` parameter.
    ///
    /// zero padding factor for computing tonal features
    pub fn tonal_zero_padding(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("tonalZeroPadding", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        MusicExtractor<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(MusicExtractor {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> MusicExtractor<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `filename`: the input audiofile
    pub fn compute(
        &mut self,
        filename: impl crate::data::TryIntoDataContainer<crate::phantom::String>,
    ) -> Result<MusicExtractorResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("filename", filename)?;
        Ok(MusicExtractorResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a>
for MusicExtractor<'a, crate::Initialized> {
    type Output = MusicExtractor<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("MusicExtractor")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct MusicExtractorResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> MusicExtractorResult<'algorithm, 'result> {
    /// Get the `resultsFrames` output from the computation result.
    ///
    /// # Description
    ///
    /// Analysis results pool with computed frame values
    pub fn results_frames(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Pool>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("resultsFrames")?)
    }
    /// Get the `results` output from the computation result.
    ///
    /// # Description
    ///
    /// Analysis results pool with across-frames statistics
    pub fn results(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Pool>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("results")?)
    }
}
