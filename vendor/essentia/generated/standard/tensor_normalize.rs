/// This algorithm performs normalization over a tensor.
/// When the axis parameter is set to -1 the input tensor is globally normalized.
/// Any other value means that the tensor will be normalized along that axis.
/// This algorithm supports Standard and MinMax normalizations.
///
/// References:
///   [1] Feature scaling - Wikipedia, the free encyclopedia,
///   https://en.wikipedia.org/wiki/Feature_scaling
#[allow(dead_code)]
pub struct TensorNormalize<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> TensorNormalize<'a, crate::Initialized> {
    /// Sets the `scaler` parameter.
    ///
    /// the type of the normalization to apply to input tensor
    pub fn scaler(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::String>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("scaler", value)?;
        Ok(self)
    }
    /// Sets the `skipConstantSlices` parameter.
    ///
    /// Whether to prevent dividing by zero constant slices (zero standard deviation)
    pub fn skip_constant_slices(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Bool>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("skipConstantSlices", value)?;
        Ok(self)
    }
    /// Sets the `axis` parameter.
    ///
    /// Normalize along the given axis. -1 to normalize along all the dimensions
    pub fn axis(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("axis", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        TensorNormalize<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(TensorNormalize {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> TensorNormalize<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `tensor`: the input tensor
    pub fn compute(
        &mut self,
        tensor: impl crate::data::TryIntoDataContainer<crate::phantom::TensorFloat>,
    ) -> Result<TensorNormalizeResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("tensor", tensor)?;
        Ok(TensorNormalizeResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a>
for TensorNormalize<'a, crate::Initialized> {
    type Output = TensorNormalize<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("TensorNormalize")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct TensorNormalizeResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> TensorNormalizeResult<'algorithm, 'result> {
    /// Get the `tensor` output from the computation result.
    ///
    /// # Description
    ///
    /// the normalized output tensor
    pub fn tensor(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::TensorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("tensor")?)
    }
}
