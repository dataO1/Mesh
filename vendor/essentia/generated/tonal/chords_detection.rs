/// This algorithm estimates chords given an input sequence of harmonic pitch class
/// profiles (HPCPs). It finds the best matching major or minor triad and outputs
/// the result as a string (e.g. A#, Bm, G#m, C). The following note names are used
/// in the output:
/// "A", "Bb", "B", "C", "C#", "D", "Eb", "E", "F", "F#", "G", "Ab".
/// Note:
///   - The algorithm assumes that the sequence of the input HPCP frames has been
/// computed with framesize = 2*hopsize
///   - The algorithm estimates a sequence of chord values corresponding to the
/// input HPCP frames (one chord value for each frame, estimated using a temporal
/// window of HPCPs centered at that frame).
///
/// Quality: experimental (prone to errors, algorithm needs improvement)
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
pub struct ChordsDetection<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> ChordsDetection<'a, crate::Initialized> {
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
    /// Sets the `windowSize` parameter.
    ///
    /// the size of the window on which to estimate the chords [s]
    pub fn window_size(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("windowSize", value)?;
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
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        ChordsDetection<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(ChordsDetection {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> ChordsDetection<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `pcp`: the pitch class profile from which to detect the chord
    pub fn compute(
        &mut self,
        pcp: impl crate::data::TryIntoDataContainer<crate::phantom::VectorVectorFloat>,
    ) -> Result<ChordsDetectionResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("pcp", pcp)?;
        Ok(ChordsDetectionResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a>
for ChordsDetection<'a, crate::Initialized> {
    type Output = ChordsDetection<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("ChordsDetection")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct ChordsDetectionResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> ChordsDetectionResult<'algorithm, 'result> {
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
    /// the strength of the chord
    pub fn strength(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("strength")?)
    }
}
