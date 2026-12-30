/// This algorithm computes the flatness of an array, which is defined as the ratio
/// between the geometric mean and the arithmetic mean.
///
/// Flatness is undefined for empty input and negative values, therefore an
/// exception is thrown in any both cases.
///
/// References:
///   [1] G. Peeters, "A large set of audio features for sound description
///   (similarity and classification) in the CUIDADO project," CUIDADO I.S.T.
///   Project Report, 2004
#[allow(dead_code)]
pub struct Flatness<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> Flatness<'a, crate::Initialized> {
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<Flatness<'a, crate::Configured>, crate::algorithm::ConfigurationError> {
        Ok(Flatness {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> Flatness<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `array`: the input array
    pub fn compute(
        &mut self,
        array: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<FlatnessResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("array", array)?;
        Ok(FlatnessResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a> for Flatness<'a, crate::Initialized> {
    type Output = Flatness<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("Flatness")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct FlatnessResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> FlatnessResult<'algorithm, 'result> {
    /// Get the `flatness` output from the computation result.
    ///
    /// # Description
    ///
    /// the flatness (ratio between the geometric and the arithmetic mean of the input
    /// array)
    pub fn flatness(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Float>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("flatness")?)
    }
}
