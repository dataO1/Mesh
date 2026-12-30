/// This algorithm calculates the minimum or maximum value of an array.
/// If the array has more than one minimum or maximum value, the index of the first
/// one is returned
#[allow(dead_code)]
pub struct MinMax<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> MinMax<'a, crate::Initialized> {
    /// Sets the `type` parameter.
    ///
    /// the type of the operation
    pub fn type_(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::String>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("type", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<MinMax<'a, crate::Configured>, crate::algorithm::ConfigurationError> {
        Ok(MinMax {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> MinMax<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `array`: the input array
    pub fn compute(
        &mut self,
        array: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<MinMaxResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("array", array)?;
        Ok(MinMaxResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a> for MinMax<'a, crate::Initialized> {
    type Output = MinMax<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("MinMax")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct MinMaxResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> MinMaxResult<'algorithm, 'result> {
    /// Get the `real` output from the computation result.
    ///
    /// # Description
    ///
    /// the minimum or maximum of the input array, according to the type parameter
    pub fn real(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Float>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("real")?)
    }
    /// Get the `int` output from the computation result.
    ///
    /// # Description
    ///
    /// the index of the value
    pub fn int(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Int>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("int")?)
    }
}
