package com.eduinsight.dto;

import jakarta.validation.constraints.NotBlank;
import lombok.Data;

@Data
public class StudentRequest {
    @NotBlank(message = "学生姓名不能为空")
    private String name;
    @NotBlank(message = "学号不能为空")
    private String studentNo;
    @NotBlank(message = "年级不能为空")
    private String grade;
    @NotBlank(message = "班级不能为空")
    private String className;
    private String gender;
    private String remark;
}
