package com.eduinsight.dto;

import jakarta.validation.constraints.NotBlank;
import lombok.Data;

@Data
public class ReportUpdateRequest {
    @NotBlank(message = "报告标题不能为空")
    private String reportTitle;
    @NotBlank(message = "报告内容不能为空")
    private String reportContent;
}
