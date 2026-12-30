/// This algorithm estimates chords using pitch profile classes on segments between
/// beats. It is similar to ChordsDetection algorithm, but the chords are estimated
/// on audio segments between each pair of consecutive beats. For each segment the
/// estimation is done based on a chroma (HPCP) vector characterizing it, which can
/// be computed by two methods:
///   - 'interbeat_median', each resulting chroma vector component is a median of
/// all the component values in the segment
///   - 'starting_beat', chroma vector is sampled from the start of the segment
/// (that is, its starting beat position) using its first frame. It makes sense if
/// chroma is preliminary smoothed.
///
/// Quality: experimental (algorithm needs evaluation)
///
/// References:
///   [1] E. Gómez, "Tonal Description of Polyphonic Audio for Music Content
///   Processing," INFORMS Journal on Computing, vol. 18, no. 3, pp. 294–304,
///   2006.
///
///   [2] D. Temperley, "What's key for key? The Krumhansl-Schmuckler
///   key-finding algorithm reconsidered", Music Perception vol. 17, no. 1,
///   pp. 65-100, 1999.
#[allow(dead_code)]
pub struct ChordsDetectionBeats<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> ChordsDetectionBeats<'a, crate::Initialized> {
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
    /// Sets the `hopSize` parameter.
    ///
    /// the hop size with which the input PCPs were computed
    pub fn hop_size(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("hopSize", value)?;
        Ok(self)
    }
    /// Sets the `chromaPick` parameter.
    ///
    /// method of calculating singleton chroma for interbeat interval
    pub fn chroma_pick(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::String>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("chromaPick", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        ChordsDetectionBeats<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(ChordsDetectionBeats {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> ChordsDetectionBeats<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `ticks`: the list of beat positions (in seconds). One chord will be outputted
    /// for each segment between two adjacent ticks. If number of ticks is smaller than
    /// 2, exception will be thrown. Those ticks that exceeded the pcp time length will
    /// be ignored.
    /// * `pcp`: the pitch class profile from which to detect the chord
    pub fn compute(
        &mut self,
        ticks: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
        pcp: impl crate::data::TryIntoDataContainer<crate::phantom::VectorVectorFloat>,
    ) -> Result<ChordsDetectionBeatsResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("ticks", ticks)?;
        self.algorithm.set_input("pcp", pcp)?;
        Ok(ChordsDetectionBeatsResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a>
for ChordsDetectionBeats<'a, crate::Initialized> {
    type Output = ChordsDetectionBeats<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("ChordsDetectionBeats")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct ChordsDetectionBeatsResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> ChordsDetectionBeatsResult<'algorithm, 'result> {
    /// Get the `chords` output from the computation result.
    ///
    /// # Description
    ///
    /// the resulting chords, from A to G
    pub fn chords(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorString>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("chords")?)
    }
    /// Get the `strength` output from the computation result.
    ///
    /// # Description
    ///
    /// the strength of the chords
    pub fn strength(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("strength")?)
    }
}
