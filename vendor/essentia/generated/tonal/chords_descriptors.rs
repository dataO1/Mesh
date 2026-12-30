/// Given a chord progression this algorithm describes it by means of key, scale,
/// histogram, and rate of change.
/// Note:
///   - chordsHistogram indexes follow the circle of fifths order, while being
/// shifted to the input key and scale
///   - key and scale are taken from the most frequent chord. In the case where
/// multiple chords are equally frequent, the chord is hierarchically chosen from
/// the circle of fifths.
///   - chords should follow this name convention `<A-G>[<#/b><m>]` (i.e. C, C#
/// or C#m are valid chords). Chord names not fitting this convention will throw
/// an exception.
///
/// Input chords vector may not be empty, otherwise an exception is thrown.
///
/// References:
///   [1] Chord progression - Wikipedia, the free encyclopedia,
///   http://en.wikipedia.org/wiki/Chord_progression
///
///   [2] Circle of fifths - Wikipedia, the free encyclopedia,
///   http://en.wikipedia.org/wiki/Circle_of_fifths
#[allow(dead_code)]
pub struct ChordsDescriptors<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> ChordsDescriptors<'a, crate::Initialized> {
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        ChordsDescriptors<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(ChordsDescriptors {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> ChordsDescriptors<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `chords`: the chord progression
    /// * `scale`: the scale of the whole song (major or minor)
    /// * `key`: the key of the whole song, from A to G
    pub fn compute(
        &mut self,
        chords: impl crate::data::TryIntoDataContainer<crate::phantom::VectorString>,
        scale: impl crate::data::TryIntoDataContainer<crate::phantom::String>,
        key: impl crate::data::TryIntoDataContainer<crate::phantom::String>,
    ) -> Result<ChordsDescriptorsResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("chords", chords)?;
        self.algorithm.set_input("scale", scale)?;
        self.algorithm.set_input("key", key)?;
        Ok(ChordsDescriptorsResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a>
for ChordsDescriptors<'a, crate::Initialized> {
    type Output = ChordsDescriptors<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("ChordsDescriptors")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct ChordsDescriptorsResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> ChordsDescriptorsResult<'algorithm, 'result> {
    /// Get the `chordsHistogram` output from the computation result.
    ///
    /// # Description
    ///
    /// the normalized histogram of chords
    pub fn chords_histogram(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("chordsHistogram")?)
    }
    /// Get the `chordsChangesRate` output from the computation result.
    ///
    /// # Description
    ///
    /// the rate at which chords change in the progression
    pub fn chords_changes_rate(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Float>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("chordsChangesRate")?)
    }
    /// Get the `chordsNumberRate` output from the computation result.
    ///
    /// # Description
    ///
    /// the ratio of different chords from the total number of chords in the progression
    pub fn chords_number_rate(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Float>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("chordsNumberRate")?)
    }
    /// Get the `chordsScale` output from the computation result.
    ///
    /// # Description
    ///
    /// the scale of the most frequent chord of the progression (either 'major' or
    /// 'minor')
    pub fn chords_scale(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::String>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("chordsScale")?)
    }
    /// Get the `chordsKey` output from the computation result.
    ///
    /// # Description
    ///
    /// the most frequent chord of the progression
    pub fn chords_key(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::String>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("chordsKey")?)
    }
}
