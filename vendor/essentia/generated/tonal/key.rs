/// This algorithm computes key estimate given a pitch class profile (HPCP). The
/// algorithm was severely adapted and changed from the original implementation for
/// readability and speed.
///
/// Key will throw exceptions either when the input pcp size is not a positive
/// multiple of 12 or if the key could not be found. Also if parameter "scale" is
/// set to "minor" and the profile type is set to "weichai"
///
///   Abouth the Key Profiles:
///   - 'Diatonic' - binary profile with diatonic notes of both modes. Could
/// be useful for ambient music or diatonic music which is not strictly 'tonal
/// functional'.
///   - 'Tonic Triad' - just the notes of the major and minor chords. Exclusively
/// for testing.
///   - 'Krumhansl' - reference key profiles after cognitive experiments with users.
/// They should work generally fine for pop music.
///   - 'Temperley' - key profiles extracted from corpus analysis of euroclassical
/// music. Therefore, they perform best on this repertoire (especially in minor).
///   - 'Shaath' -  profiles based on Krumhansl's specifically tuned to popular and
/// electronic music.
///   - 'Noland' - profiles from Bach's 'Well Tempered Klavier'.
///   - 'edma' - automatic profiles extracted from corpus analysis of electronic
/// dance music [3]. They normally perform better that Shaath's
///   - 'edmm' - automatic profiles extracted from corpus analysis of electronic
/// dance music and manually tweaked according to heuristic observation. It will
/// report major modes (which are poorly represented in EDM) as minor, but improve
/// performance otherwise [3].
///   - 'braw' - profiles obtained by calculating the median profile for each mode
/// from a subset of BeatPort dataset. There is an extra profile obtained from
/// ambiguous tracks that are reported as minor [4]
///   - 'bgate' - same as braw but zeroing the 4 less relevant elements of each
/// profile [4]
///
/// The standard mode of the algorithm estimates key/scale for a given HPCP vector.
///
/// The streaming mode first accumulates a stream of HPCP vectors and computes its
/// mean to provide the estimation. In this mode, the algorithm can apply a tuning
/// correction, based on peaks in the bins of the accumulated HPCP distribution [3]
/// (the `averageDetuningCorrection` parameter). This detuning approach requires a
/// high resolution of the input HPCP vectors (`pcpSize` larger than 12).
///
/// References:
///   [1] E. Gómez, "Tonal Description of Polyphonic Audio for Music Content
///   Processing," INFORMS Journal on Computing, vol. 18, no. 3, pp. 294–304,
///   2006.
///
///   [2] D. Temperley, "What's key for key? The Krumhansl-Schmuckler
///   key-finding algorithm reconsidered", Music Perception vol. 17, no. 1,
///   pp. 65-100, 1999.
///
///   [3] Á. Faraldo, E. Gómez, S. Jordà, P.Herrera, "Key Estimation in Electronic
///   Dance Music. Proceedings of the 38th International Conference on information
///   Retrieval, pp. 335-347, 2016.
///
///   [4] Faraldo, Á., Jordà, S., & Herrera, P. (2017, June). A multi-profile method
///   for key estimation in edm. In Audio Engineering Society Conference: 2017 AES
///   International Conference on Semantic Audio. Audio Engineering Society.
#[allow(dead_code)]
pub struct Key<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> Key<'a, crate::Initialized> {
    /// Sets the `pcpSize` parameter.
    ///
    /// number of array elements used to represent a semitone times 12 (this parameter
    /// is only a hint, during computation, the size of the input PCP is used instead)
    pub fn pcp_size(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("pcpSize", value)?;
        Ok(self)
    }
    /// Sets the `useMajMin` parameter.
    ///
    /// use a third profile called 'majmin' for ambiguous tracks [4]. Only avalable for
    /// the edma, bgate and braw profiles
    pub fn use_maj_min(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Bool>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("useMajMin", value)?;
        Ok(self)
    }
    /// Sets the `slope` parameter.
    ///
    /// value of the slope of the exponential harmonic contribution to the polyphonic
    /// profile
    pub fn slope(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("slope", value)?;
        Ok(self)
    }
    /// Sets the `profileType` parameter.
    ///
    /// the type of polyphic profile to use for correlation calculation
    pub fn profile_type(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::String>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("profileType", value)?;
        Ok(self)
    }
    /// Sets the `usePolyphony` parameter.
    ///
    /// enables the use of polyphonic profiles to define key profiles (this includes the
    /// contributions from triads as well as pitch harmonics)
    pub fn use_polyphony(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Bool>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("usePolyphony", value)?;
        Ok(self)
    }
    /// Sets the `useThreeChords` parameter.
    ///
    /// consider only the 3 main triad chords of the key (T, D, SD) to build the
    /// polyphonic profiles
    pub fn use_three_chords(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Bool>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("useThreeChords", value)?;
        Ok(self)
    }
    /// Sets the `numHarmonics` parameter.
    ///
    /// number of harmonics that should contribute to the polyphonic profile (1 only
    /// considers the fundamental harmonic)
    pub fn num_harmonics(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("numHarmonics", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<Key<'a, crate::Configured>, crate::algorithm::ConfigurationError> {
        Ok(Key {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> Key<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `pcp`: the input pitch class profile
    pub fn compute(
        &mut self,
        pcp: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<KeyResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("pcp", pcp)?;
        Ok(KeyResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a> for Key<'a, crate::Initialized> {
    type Output = Key<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("Key")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct KeyResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> KeyResult<'algorithm, 'result> {
    /// Get the `firstToSecondRelativeStrength` output from the computation result.
    ///
    /// # Description
    ///
    /// the relative strength difference between the best estimate and second best
    /// estimate of the key
    pub fn first_to_second_relative_strength(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Float>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("firstToSecondRelativeStrength")?)
    }
    /// Get the `scale` output from the computation result.
    ///
    /// # Description
    ///
    /// the scale of the key (major or minor)
    pub fn scale(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::String>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("scale")?)
    }
    /// Get the `key` output from the computation result.
    ///
    /// # Description
    ///
    /// the estimated key, from A to G
    pub fn key(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::String>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("key")?)
    }
    /// Get the `strength` output from the computation result.
    ///
    /// # Description
    ///
    /// the strength of the estimated key
    pub fn strength(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Float>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("strength")?)
    }
}
