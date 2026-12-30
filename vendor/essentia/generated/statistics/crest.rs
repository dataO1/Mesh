/// This algorithm computes the crest of an array. The crest is defined as the ratio
/// between the maximum value and the arithmetic mean of an array. Typically it is
/// used on the magnitude spectrum.
///
/// Crest cannot be computed neither on empty arrays nor arrays which contain
/// negative values. In such cases, exceptions will be thrown.
///
/// References:
///   [1] G. Peeters, "A large set of audio features for sound description
///   (similarity and classification) in the CUIDADO project," CUIDADO I.S.T.
///   Project Report, 2004
#[allow(dead_code)]
pub struct Crest<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> Crest<'a, crate::Initialized> {
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<Crest<'a, crate::Configured>, crate::algorithm::ConfigurationError> {
        Ok(Crest {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> Crest<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `array`: the input array (cannot contain negative values, and must be non-
    /// empty)
    pub fn compute(
        &mut self,
        array: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<CrestResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("array", array)?;
        Ok(CrestResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a> for Crest<'a, crate::Initialized> {
    type Output = Crest<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("Crest")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct CrestResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> CrestResult<'algorithm, 'result> {
    /// Get the `crest` output from the computation result.
    ///
    /// # Description
    ///
    /// the crest of the input array
    pub fn crest(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Float>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("crest")?)
    }
}
