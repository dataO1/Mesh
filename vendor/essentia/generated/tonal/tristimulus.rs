/// This algorithm calculates the tristimulus of a signal given its harmonic
/// peaks. The tristimulus has been introduced as a timbre equivalent to the color
/// attributes in the vision. Tristimulus measures the mixture of harmonics in a
/// given sound, grouped into three sections. The first tristimulus measures the
/// relative weight of the first harmonic; the second tristimulus measures the
/// relative weight of the second, third, and fourth harmonics taken together;
/// and the third tristimulus measures the relative weight of all the remaining
/// harmonics.
///
/// Tristimulus is intended to be fed by the output of the HarmonicPeaks algorithm.
/// The algorithm throws an exception when the input frequencies are not in
/// ascending order and/or if the input vectors are of different sizes.
///
/// References:
///   [1] Tristimulus (audio) - Wikipedia, the free encyclopedia
///   http://en.wikipedia.org/wiki/Tristimulus_%28audio%29
///
///   [2] G. Peeters, "A large set of audio features for sound description
///   (similarity and classification) in the CUIDADO project," CUIDADO I.S.T.
///   Project Report, 2004
#[allow(dead_code)]
pub struct Tristimulus<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> Tristimulus<'a, crate::Initialized> {
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        Tristimulus<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(Tristimulus {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> Tristimulus<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `frequencies`: the frequencies of the harmonic peaks ordered by frequency
    /// * `magnitudes`: the magnitudes of the harmonic peaks ordered by frequency
    pub fn compute(
        &mut self,
        frequencies: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
        magnitudes: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<TristimulusResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("frequencies", frequencies)?;
        self.algorithm.set_input("magnitudes", magnitudes)?;
        Ok(TristimulusResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a> for Tristimulus<'a, crate::Initialized> {
    type Output = Tristimulus<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("Tristimulus")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct TristimulusResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> TristimulusResult<'algorithm, 'result> {
    /// Get the `tristimulus` output from the computation result.
    ///
    /// # Description
    ///
    /// a three-element vector that measures the mixture of harmonics of the given
    /// spectrum
    pub fn tristimulus(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("tristimulus")?)
    }
}
