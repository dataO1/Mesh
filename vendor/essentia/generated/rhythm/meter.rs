/// This algorithm estimates the time signature of a given beatogram by finding the
/// highest correlation between beats.
///
/// Quality: experimental (not evaluated, do not use)
#[allow(dead_code)]
pub struct Meter<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> Meter<'a, crate::Initialized> {
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<Meter<'a, crate::Configured>, crate::algorithm::ConfigurationError> {
        Ok(Meter {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> Meter<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `beatogram`: filtered matrix loudness
    pub fn compute(
        &mut self,
        beatogram: impl crate::data::TryIntoDataContainer<
            crate::phantom::VectorVectorFloat,
        >,
    ) -> Result<MeterResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("beatogram", beatogram)?;
        Ok(MeterResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a> for Meter<'a, crate::Initialized> {
    type Output = Meter<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("Meter")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct MeterResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> MeterResult<'algorithm, 'result> {
    /// Get the `meter` output from the computation result.
    ///
    /// # Description
    ///
    /// the time signature
    pub fn meter(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Float>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("meter")?)
    }
}
