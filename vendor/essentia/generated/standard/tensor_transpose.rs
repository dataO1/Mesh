/// This algorithm performs transpositions over the axes of a tensor.
#[allow(dead_code)]
pub struct TensorTranspose<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> TensorTranspose<'a, crate::Initialized> {
    /// Sets the `permutation` parameter.
    ///
    /// permutation of [0,1,2,3]. The i'th dimension of the returned tensor will
    /// correspond to the dimension numbered permutation[i] of the input.
    pub fn permutation(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::VectorInt>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("permutation", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        TensorTranspose<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(TensorTranspose {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> TensorTranspose<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `tensor`: the input tensor
    pub fn compute(
        &mut self,
        tensor: impl crate::data::TryIntoDataContainer<crate::phantom::TensorFloat>,
    ) -> Result<TensorTransposeResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("tensor", tensor)?;
        Ok(TensorTransposeResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a>
for TensorTranspose<'a, crate::Initialized> {
    type Output = TensorTranspose<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("TensorTranspose")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct TensorTransposeResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> TensorTransposeResult<'algorithm, 'result> {
    /// Get the `tensor` output from the computation result.
    ///
    /// # Description
    ///
    /// the transposed output tensor
    pub fn tensor(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::TensorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("tensor")?)
    }
}
