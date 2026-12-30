/// This algorithm corrects the fundamental frequency estimations for a sequence of
/// frames given pitch values together with their confidence values. In particular,
/// it removes non-confident parts and spurious jumps in pitch and applies octave
/// corrections.
///
/// They can be computed with the PitchYinFFT, PitchYin, or PredominantPitchMelodia
/// algorithms.
/// If you use PredominantPitchMelodia with guessUnvoiced=True, set
/// useAbsolutePitchConfidence=True.
///
/// The algorithm can be used for any type of monophonic and heterophonic music.
///
/// The original algorithm [1] was proposed to be used for Makam music and employs
/// signal"energy" of frames instead of pitch confidence.
///
/// References:
///   [1] B. Bozkurt, "An Automatic Pitch Analysis Method for Turkish Maqam
///   Music," Journal of New Music Research. 37(1), 1-13.
#[allow(dead_code)]
pub struct PitchFilter<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> PitchFilter<'a, crate::Initialized> {
    /// Sets the `minChunkSize` parameter.
    ///
    /// minumum number of frames in non-zero pitch chunks
    pub fn min_chunk_size(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("minChunkSize", value)?;
        Ok(self)
    }
    /// Sets the `useAbsolutePitchConfidence` parameter.
    ///
    /// treat negative pitch confidence values as positive (use with melodia
    /// guessUnvoiced=True)
    pub fn use_absolute_pitch_confidence(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Bool>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("useAbsolutePitchConfidence", value)?;
        Ok(self)
    }
    /// Sets the `confidenceThreshold` parameter.
    ///
    /// ratio between the average confidence of the most confident chunk and the minimum
    /// allowed average confidence of a chunk
    pub fn confidence_threshold(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("confidenceThreshold", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        PitchFilter<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(PitchFilter {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> PitchFilter<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `pitch`: vector of pitch values for the input frames [Hz]
    /// * `pitch_confidence`: vector of pitch confidence values for the input frames
    pub fn compute(
        &mut self,
        pitch: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
        pitch_confidence: impl crate::data::TryIntoDataContainer<
            crate::phantom::VectorFloat,
        >,
    ) -> Result<PitchFilterResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("pitch", pitch)?;
        self.algorithm.set_input("pitch_confidence", pitch_confidence)?;
        Ok(PitchFilterResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a> for PitchFilter<'a, crate::Initialized> {
    type Output = PitchFilter<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("PitchFilter")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct PitchFilterResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> PitchFilterResult<'algorithm, 'result> {
    /// Get the `pitchFiltered` output from the computation result.
    ///
    /// # Description
    ///
    /// vector of corrected pitch values [Hz]
    pub fn pitch_filtered(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("pitchFiltered")?)
    }
}
