/// This algorithm estimates the single gaussian distribution for a matrix of
/// feature vectors. For example, using the single gaussian on descriptors like MFCC
/// with the symmetric Kullback-Leibler divergence might be a much better option
/// than just the mean and variance of the descriptors over a whole signal.
///
/// An exception is thrown if the covariance of the input matrix is singular or if
/// the input matrix is empty.
///
/// References:
///   [1] E. Pampalk, "Computational models of music similarity and their
///   application in music information retrieval,” Vienna University of
///   Technology, 2006.
#[allow(dead_code)]
pub struct SingleGaussian<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> SingleGaussian<'a, crate::Initialized> {
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        SingleGaussian<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(SingleGaussian {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> SingleGaussian<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `matrix`: the input data matrix (e.g. the MFCC descriptor over frames)
    pub fn compute(
        &mut self,
        matrix: impl crate::data::TryIntoDataContainer<crate::phantom::MatrixFloat>,
    ) -> Result<SingleGaussianResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("matrix", matrix)?;
        Ok(SingleGaussianResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a>
for SingleGaussian<'a, crate::Initialized> {
    type Output = SingleGaussian<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("SingleGaussian")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct SingleGaussianResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> SingleGaussianResult<'algorithm, 'result> {
    /// Get the `mean` output from the computation result.
    ///
    /// # Description
    ///
    /// the mean of the values
    pub fn mean(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("mean")?)
    }
    /// Get the `covariance` output from the computation result.
    ///
    /// # Description
    ///
    /// the covariance matrix
    pub fn covariance(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::MatrixFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("covariance")?)
    }
    /// Get the `inverseCovariance` output from the computation result.
    ///
    /// # Description
    ///
    /// the inverse of the covariance matrix
    pub fn inverse_covariance(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::MatrixFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("inverseCovariance")?)
    }
}
